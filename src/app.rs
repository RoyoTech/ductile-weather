//! Maquina de estados, layout y eventos del widget.
//!
//! `logic()` gestiona la red y los temporizadores; `ui()` solo dibuja y
//! reacciona a la entrada. Nunca se llama a `request_repaint` de forma
//! incondicional: la red despierta la interfaz al responder y los temporizadores
//! usan `request_repaint_after`.

use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

use crate::egui::{
    Align, Align2, Color32, Layout, RichText, Sense, Vec2, ViewportCommand, WindowLevel,
};

use crate::api::{self, ApiError, NetRequest, NetResponse};
use crate::config::{self, AppConfig};
use crate::egui;
use crate::icons::{self, UiIcon};
use crate::theme;
use crate::weather::{self, Forecast, GeoPlace, TemperatureUnit};

/// Refresco automatico del pronostico.
pub const AUTO_REFRESH_INTERVAL: Duration = Duration::from_secs(600);
/// Espera tras la ultima pulsacion antes de buscar.
pub const SEARCH_DEBOUNCE: Duration = Duration::from_millis(350);
/// Longitud minima (caracteres Unicode) para buscar.
pub const MIN_SEARCH_CHARS: usize = 2;
/// Limite de caracteres del campo de busqueda.
pub const CHAR_LIMIT: usize = 80;

/// Fase de la carga del pronostico.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum LoadPhase {
    #[default]
    Idle,
    Loading,
    Ready,
    Error {
        message: String,
    },
}

/// Pronostico vigente mas su estado; un error nunca borra los datos.
#[derive(Debug, Default)]
pub struct ForecastState {
    pub data: Option<Forecast>,
    pub phase: LoadPhase,
    pub fetched_at: Option<Instant>,
}

/// Fase de la busqueda de ciudades.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum SearchPhase {
    #[default]
    Idle,
    Debouncing,
    Loading,
    Ready,
    Empty,
    Error(String),
}

/// Estado del buscador inline.
#[derive(Debug, Default)]
pub struct SearchState {
    pub open: bool,
    pub query: String,
    pub results: Vec<GeoPlace>,
    pub phase: SearchPhase,
    pub last_edit_at: Option<Instant>,
    pub focus_requested: bool,
}

/// Aplica una respuesta de pronostico respetando el ultimo dato valido.
pub fn apply_forecast_result(
    state: &mut ForecastState,
    result: Result<Forecast, ApiError>,
    now: Instant,
) {
    match result {
        Ok(forecast) => {
            state.data = Some(forecast);
            state.fetched_at = Some(now);
            state.phase = LoadPhase::Ready;
        }
        Err(error) => {
            state.phase = LoadPhase::Error {
                message: error.message,
            };
        }
    }
}

/// Aplica una respuesta de geocoding al buscador.
pub fn apply_geocode_result(state: &mut SearchState, result: Result<Vec<GeoPlace>, ApiError>) {
    match result {
        Ok(places) => {
            if places.is_empty() {
                state.results.clear();
                state.phase = SearchPhase::Empty;
            } else {
                state.results = places;
                state.phase = SearchPhase::Ready;
            }
        }
        Err(error) => {
            state.results.clear();
            state.phase = SearchPhase::Error(error.message);
        }
    }
}

/// Una respuesta solo se aplica si corresponde a la peticion activa.
pub fn is_active_request(active: Option<u64>, incoming: u64) -> bool {
    active == Some(incoming)
}

/// Aplicacion principal del widget.
pub struct DuctileApp {
    config: AppConfig,
    forecast: ForecastState,
    search: SearchState,
    net_tx: Sender<NetRequest>,
    net_rx: Receiver<NetResponse>,
    next_request_id: u64,
    active_forecast_request: Option<u64>,
    active_geocode_request: Option<u64>,
    next_refresh_at: Option<Instant>,
    notice: Option<String>,
}

impl DuctileApp {
    /// Construye el estado, arranca el hilo de red y lanza la primera peticion.
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        config: AppConfig,
        warning: Option<String>,
    ) -> Self {
        let (net_tx, net_rx) = api::spawn_worker(cc.egui_ctx.clone());
        let mut app = Self {
            config,
            forecast: ForecastState::default(),
            search: SearchState::default(),
            net_tx,
            net_rx,
            next_request_id: 0,
            active_forecast_request: None,
            active_geocode_request: None,
            next_refresh_at: None,
            notice: warning,
        };
        if !config::exists() {
            let _ = config::save(&app.config);
        }
        app.request_forecast(true);
        app
    }

    fn request_forecast(&mut self, clear_data: bool) {
        self.next_request_id = self.next_request_id.wrapping_add(1);
        let request_id = self.next_request_id;
        self.active_forecast_request = Some(request_id);
        if clear_data {
            self.forecast.data = None;
            self.forecast.fetched_at = None;
        }
        self.forecast.phase = LoadPhase::Loading;
        let request = NetRequest::Forecast {
            request_id,
            latitude: self.config.city.latitude,
            longitude: self.config.city.longitude,
        };
        if self.net_tx.send(request).is_err() {
            self.active_forecast_request = None;
            self.forecast.phase = LoadPhase::Error {
                message: "No se pudo iniciar la solicitud meteorológica.".to_owned(),
            };
            self.next_refresh_at = Some(Instant::now() + AUTO_REFRESH_INTERVAL);
        }
    }

    fn request_geocode(&mut self, query: String) {
        self.next_request_id = self.next_request_id.wrapping_add(1);
        let request_id = self.next_request_id;
        self.active_geocode_request = Some(request_id);
        self.search.phase = SearchPhase::Loading;
        if self
            .net_tx
            .send(NetRequest::Geocode { request_id, query })
            .is_err()
        {
            self.active_geocode_request = None;
            self.search.phase = SearchPhase::Error("No se pudo iniciar la búsqueda.".to_owned());
        }
    }

    fn persist(&mut self) {
        match config::save(&self.config) {
            Ok(()) => self.notice = None,
            Err(error) => self.notice = Some(error),
        }
    }

    fn poll_network(&mut self) {
        let now = Instant::now();
        loop {
            match self.net_rx.try_recv() {
                Ok(NetResponse::Forecast { request_id, result }) => {
                    if !is_active_request(self.active_forecast_request, request_id) {
                        continue;
                    }
                    self.active_forecast_request = None;
                    apply_forecast_result(&mut self.forecast, result, now);
                    self.next_refresh_at = Some(now + AUTO_REFRESH_INTERVAL);
                }
                Ok(NetResponse::Geocode { request_id, result }) => {
                    if !is_active_request(self.active_geocode_request, request_id) {
                        continue;
                    }
                    self.active_geocode_request = None;
                    apply_geocode_result(&mut self.search, result);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
            }
        }
    }

    fn handle_timers(&mut self, ctx: &egui::Context) {
        let now = Instant::now();

        if self.active_forecast_request.is_none() {
            if let Some(due) = self.next_refresh_at {
                if now >= due {
                    self.request_forecast(false);
                }
            }
        }

        let mut next_wake: Option<Duration> = None;

        if self.search.open && matches!(self.search.phase, SearchPhase::Debouncing) {
            if let Some(edited_at) = self.search.last_edit_at {
                let elapsed = now.saturating_duration_since(edited_at);
                if elapsed >= SEARCH_DEBOUNCE {
                    let query = self.search.query.trim().to_owned();
                    if query.chars().count() >= MIN_SEARCH_CHARS {
                        self.request_geocode(query);
                    }
                } else {
                    let remaining = SEARCH_DEBOUNCE.saturating_sub(elapsed);
                    next_wake = Some(next_wake.map_or(remaining, |current| current.min(remaining)));
                }
            }
        }

        if self.active_forecast_request.is_none() {
            if let Some(due) = self.next_refresh_at {
                let remaining = due.saturating_duration_since(now);
                next_wake = Some(next_wake.map_or(remaining, |current| current.min(remaining)));
            }
        }

        if let Some(fetched_at) = self.forecast.fetched_at {
            let elapsed = now.saturating_duration_since(fetched_at);
            let remaining = Duration::from_secs(60 - elapsed.as_secs() % 60);
            next_wake = Some(next_wake.map_or(remaining, |current| current.min(remaining)));
        }

        if let Some(wake) = next_wake {
            ctx.request_repaint_after(wake.max(Duration::from_millis(50)));
        }
    }

    fn toggle_pin(&mut self, ctx: &egui::Context) {
        self.config.always_on_top = !self.config.always_on_top;
        let level = if self.config.always_on_top {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        };
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
        self.persist();
    }

    fn toggle_search(&mut self) {
        self.search.open = !self.search.open;
        if self.search.open {
            self.search.results.clear();
            self.search.phase = SearchPhase::Idle;
            self.search.last_edit_at = None;
            self.search.focus_requested = true;
        } else {
            self.close_search();
        }
    }

    fn close_search(&mut self) {
        self.search.open = false;
        self.search.results.clear();
        self.search.phase = SearchPhase::Idle;
        self.search.last_edit_at = None;
        self.search.focus_requested = false;
        self.active_geocode_request = None;
    }

    fn select_city(&mut self, place: &GeoPlace) {
        self.config.city = place.to_city();
        self.persist();
        self.close_search();
        self.request_forecast(true);
    }

    fn header_ui(&mut self, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        let drag = ui.interact(
            rect,
            ui.scope_id().with("ductile-drag"),
            Sense::click_and_drag(),
        );
        if drag.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::icon_button(ui, UiIcon::Close, "Cerrar") {
                ui.ctx().send_viewport_cmd(ViewportCommand::Close);
            }
            if theme::icon_button(ui, UiIcon::Pin, "Siempre visible") {
                self.toggle_pin(ui.ctx());
            }
        });

        // La ciudad se ancla a la izquierda de la cabecera, sin empujar los botones.
        let title_rect = egui::Rect::from_min_max(
            egui::pos2(rect.left(), rect.center().y - 9.0),
            egui::pos2(
                (rect.right() - 66.0).max(rect.left()),
                rect.center().y + 9.0,
            ),
        );
        let title = self.config.city.display_name();
        let mut job = egui::text::LayoutJob::single_section(
            title,
            egui::TextFormat {
                font_id: theme::inter_medium(14.0),
                color: theme::TEXT_PRIMARY,
                ..Default::default()
            },
        );
        job.wrap = egui::text::TextWrapping {
            max_width: title_rect.width(),
            max_rows: 1,
            overflow_character: Some('…'),
            ..Default::default()
        };
        let painter = ui.painter();
        let galley = painter.layout_job(job);
        painter.galley(
            egui::pos2(
                title_rect.left(),
                title_rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            theme::TEXT_PRIMARY,
        );
    }

    fn footer_ui(&mut self, ui: &mut egui::Ui) {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::icon_button(ui, UiIcon::Search, "Buscar ciudad") {
                self.toggle_search();
            }
            let can_refresh =
                !matches!(self.forecast.phase, LoadPhase::Loading) && !self.search.open;
            let refresh = ui
                .add_enabled_ui(can_refresh, |ui| {
                    theme::icon_button(ui, UiIcon::Refresh, "Actualizar ahora")
                })
                .inner;
            if refresh {
                self.request_forecast(false);
            }
            if theme::badge_button(ui, self.config.unit.symbol()).clicked() {
                self.config.unit = self.config.unit.toggle();
                self.persist();
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let label = match self.forecast.fetched_at {
                    Some(fetched_at) => {
                        weather::updated_label(Instant::now().saturating_duration_since(fetched_at))
                    }
                    None => "Sin datos todavía".to_owned(),
                };
                let tooltip = match self.forecast.data.as_ref() {
                    Some(forecast) if !forecast.timezone.is_empty() => {
                        format!("Fuente: Open-Meteo · {}", forecast.timezone)
                    }
                    _ => "Fuente: Open-Meteo".to_owned(),
                };
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 16.0), Sense::hover());
                theme::paint_tabular_text_elided(
                    &ui.painter_at(rect),
                    egui::pos2(rect.left(), rect.center().y),
                    Align2::LEFT_CENTER,
                    &label,
                    theme::inter_regular(10.5),
                    theme::TEXT_SECONDARY,
                    rect.width(),
                );
                let _ = response.on_hover_text(tooltip);
            });
        });
    }

    fn search_ui(&mut self, ui: &mut egui::Ui) {
        theme::section_heading(ui, "BUSCAR CIUDAD");
        ui.add_space(6.0);

        let response = ui.add(
            egui::TextEdit::singleline(&mut self.search.query)
                .hint_text("Buscar ciudad…")
                .font(theme::inter_regular(14.0))
                .text_color(theme::TEXT_PRIMARY)
                .desired_width(f32::INFINITY)
                .margin(egui::Margin {
                    left: 12,
                    right: 12,
                    top: 8,
                    bottom: 8,
                }),
        );
        if self.search.focus_requested {
            response.request_focus();
            self.search.focus_requested = false;
        }
        if self.search.query.chars().count() > CHAR_LIMIT {
            self.search.query = self.search.query.chars().take(CHAR_LIMIT).collect();
        }
        if response.changed() {
            self.search.last_edit_at = Some(Instant::now());
            self.active_geocode_request = None;
            let length = self.search.query.trim().chars().count();
            if length >= MIN_SEARCH_CHARS {
                self.search.phase = SearchPhase::Debouncing;
                ui.ctx().request_repaint_after(SEARCH_DEBOUNCE);
            } else {
                self.search.phase = SearchPhase::Idle;
                self.search.results.clear();
            }
        }

        let enter = ui.input(|input| input.key_pressed(egui::Key::Enter));
        if enter && (response.has_focus() || response.lost_focus()) {
            let query = self.search.query.trim().to_owned();
            if query.chars().count() >= MIN_SEARCH_CHARS {
                self.request_geocode(query);
            }
        }
        let escape = ui.input(|input| input.key_pressed(egui::Key::Escape));
        if escape {
            self.close_search();
            return;
        }

        ui.add_space(8.0);
        let status = match &self.search.phase {
            SearchPhase::Idle => Some("Escribe al menos dos letras para buscar."),
            SearchPhase::Debouncing => Some("Buscando…"),
            SearchPhase::Loading => Some("Consultando Open-Meteo…"),
            SearchPhase::Empty => Some("No se encontraron ciudades con ese nombre."),
            SearchPhase::Ready | SearchPhase::Error(_) => None,
        };
        if let Some(message) = status {
            ui.label(
                RichText::new(message)
                    .font(theme::inter_regular(12.0))
                    .color(theme::TEXT_SECONDARY),
            );
        }
        if let SearchPhase::Error(message) = &self.search.phase {
            let message = message.clone();
            ui.label(
                RichText::new(message)
                    .font(theme::inter_regular(12.0))
                    .color(theme::PINK),
            );
        }

        if self.search.phase == SearchPhase::Ready {
            ui.add_space(4.0);
            let mut selected: Option<usize> = None;
            for (index, place) in self.search.results.iter().enumerate() {
                if result_row(ui, index, place) {
                    selected = Some(index);
                }
            }
            if let Some(index) = selected {
                if let Some(place) = self.search.results.get(index).cloned() {
                    self.select_city(&place);
                }
            }
        }
    }

    fn error_card(&mut self, ui: &mut egui::Ui, message: &str) {
        ui.add_space(24.0);
        ui.label(
            RichText::new("No se pudo cargar el pronóstico")
                .font(theme::inter_medium(15.0))
                .color(theme::TEXT_PRIMARY),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(message)
                .font(theme::inter_regular(12.0))
                .color(theme::TEXT_SECONDARY),
        );
        ui.add_space(14.0);
        if theme::pill_button(ui, "Reintentar").clicked() {
            self.request_forecast(false);
        }
    }

    fn error_banner(&mut self, ui: &mut egui::Ui, message: &str) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 52.0), Sense::hover());
        let painter = ui.painter();
        theme::card(painter, rect, 14);
        painter.text(
            egui::pos2(rect.left() + 12.0, rect.center().y),
            Align2::LEFT_CENTER,
            message,
            theme::inter_regular(11.0),
            theme::PINK,
        );
        ui.add_space(6.0);
        let clicked = ui
            .with_layout(Layout::left_to_right(Align::Center), |ui| {
                theme::pill_button(ui, "Reintentar").clicked()
            })
            .inner;
        if clicked {
            self.request_forecast(false);
        }
        ui.add_space(6.0);
    }

    fn weather_ui(&mut self, ui: &mut egui::Ui) {
        let unit = self.config.unit;
        let forecast = self.forecast.data.clone();
        let phase = self.forecast.phase.clone();

        if let LoadPhase::Error { message } = &phase {
            if forecast.is_some() {
                self.error_banner(ui, message);
            }
        }

        match forecast {
            Some(forecast) => paint_forecast(ui, &forecast, unit),
            None => match &phase {
                LoadPhase::Error { message } => self.error_card(ui, message),
                _ => loading_card(ui),
            },
        }
    }
}

fn paint_forecast(ui: &mut egui::Ui, forecast: &Forecast, unit: TemperatureUnit) {
    let width = ui.available_width();
    let (hero, _) = ui.allocate_exact_size(Vec2::new(width, theme::HERO_H), Sense::hover());
    {
        let painter = ui.painter();
        theme::paint_halo(
            painter,
            egui::pos2(hero.left() + 165.0, hero.top() + 42.0),
            88.0,
        );
        let icon_rect = egui::Rect::from_min_size(
            egui::pos2(hero.left(), hero.top() + 24.0),
            Vec2::splat(76.0),
        );
        icons::paint_weather_icon(
            painter,
            icon_rect,
            weather::weather_icon(forecast.current.code),
            theme::PINK,
        );
        let temperature = weather::format_temperature_precise(forecast.current.temperature_c, unit);
        theme::paint_tabular_gradient_text(
            painter,
            egui::pos2(hero.left() + 104.0, hero.top()),
            &temperature,
            theme::inter_semibold(theme::TEMP_SIZE),
            theme::PINK,
            theme::SKY,
            theme::TEMP_TRACKING,
        );
        painter.text(
            egui::pos2(hero.left() + 104.0, hero.top() + 84.0),
            Align2::LEFT_TOP,
            weather::condition_es(forecast.current.code),
            theme::inter_regular(15.0),
            theme::TEXT_SECONDARY,
        );
        theme::paint_tabular_text(
            painter,
            egui::pos2(hero.left() + 104.0, hero.top() + 104.0),
            Align2::LEFT_TOP,
            &format!(
                "Sensación de {}",
                weather::format_temperature_precise(forecast.current.apparent_c, unit)
            ),
            theme::inter_regular(12.0),
            theme::TEXT_SECONDARY,
        );
    }

    theme::separator(ui);
    theme::section_heading(ui, "PRONÓSTICO DE 7 DÍAS");

    if forecast.daily.is_empty() {
        ui.label(
            RichText::new("Sin días en el pronóstico.")
                .font(theme::inter_regular(12.0))
                .color(theme::TEXT_SECONDARY),
        );
        return;
    }

    let week_min = forecast
        .daily
        .iter()
        .map(|day| day.temp_min_c)
        .fold(f64::INFINITY, f64::min);
    let week_max = forecast
        .daily
        .iter()
        .map(|day| day.temp_max_c)
        .fold(f64::NEG_INFINITY, f64::max);

    for (index, day) in forecast.daily.iter().enumerate() {
        let width = ui.available_width();
        let (row, _) = ui.allocate_exact_size(Vec2::new(width, theme::ROW_H), Sense::hover());
        let painter = ui.painter();
        let label = weather::day_label(index, day.date);
        painter.text(
            egui::pos2(row.left() + 4.0, row.center().y),
            Align2::LEFT_CENTER,
            label,
            theme::inter_medium(13.0),
            if index == 0 {
                theme::TEXT_PRIMARY
            } else {
                theme::TEXT_SECONDARY
            },
        );
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(row.left() + 76.0, row.center().y),
            Vec2::splat(28.0),
        );
        icons::paint_weather_icon(
            painter,
            icon_rect,
            // El dia de hoy usa el codigo actual: asi la lista concuerda con el heroe.
            weather::weather_icon(if index == 0 {
                forecast.current.code
            } else {
                day.code
            }),
            theme::SKY,
        );
        theme::paint_tabular_text(
            painter,
            egui::pos2(row.left() + 96.0 + 36.0, row.center().y),
            Align2::RIGHT_CENTER,
            &weather::format_temperature(day.temp_min_c, unit),
            theme::inter_regular(12.5),
            theme::TEXT_SECONDARY,
        );
        let bar = egui::Rect::from_min_max(
            egui::pos2(row.left() + 140.0, row.center().y - 6.0),
            egui::pos2(row.right() - 48.0, row.center().y + 6.0),
        );
        theme::range_bar(
            painter,
            bar,
            day.temp_min_c,
            day.temp_max_c,
            week_min,
            week_max,
        );
        theme::paint_tabular_text(
            painter,
            egui::pos2(row.right() - 4.0, row.center().y),
            Align2::RIGHT_CENTER,
            &weather::format_temperature(day.temp_max_c, unit),
            theme::inter_semibold(13.0),
            theme::TEXT_PRIMARY,
        );
    }
}

fn loading_card(ui: &mut egui::Ui) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 200.0), Sense::hover());
    let painter = ui.painter();
    theme::paint_halo(painter, rect.center(), 76.0);
    painter.text(
        rect.center() + Vec2::new(0.0, -10.0),
        Align2::CENTER_CENTER,
        "Cargando el pronóstico…",
        theme::inter_medium(14.0),
        theme::TEXT_PRIMARY,
    );
    painter.text(
        rect.center() + Vec2::new(0.0, 12.0),
        Align2::CENTER_CENTER,
        "Open-Meteo · sin API key",
        theme::inter_regular(11.0),
        theme::TEXT_SECONDARY,
    );
}

fn result_row(ui: &mut egui::Ui, index: usize, place: &GeoPlace) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 52.0), Sense::click());
    let progress = ui.ctx().animate_bool_with_time(
        response.id.with(index),
        response.hovered(),
        theme::HOVER_TIME,
    );
    let painter = ui.painter();
    if progress > 0.0 {
        theme::card(painter, rect.shrink(2.0), (8.0 + 22.0 * progress) as u8);
    }
    painter.text(
        egui::pos2(rect.left() + 6.0, rect.center().y - 8.0),
        Align2::LEFT_CENTER,
        &place.name,
        theme::inter_medium(13.5),
        theme::TEXT_PRIMARY,
    );
    let subtitle = place.subtitle();
    if !subtitle.is_empty() {
        painter.text(
            egui::pos2(rect.left() + 6.0, rect.center().y + 9.0),
            Align2::LEFT_CENTER,
            subtitle,
            theme::inter_regular(11.0),
            theme::TEXT_SECONDARY,
        );
    }
    response.clicked()
}

impl eframe::App for DuctileApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_network();
        self.handle_timers(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        theme::paint_window_background(ui.painter(), ui.max_rect());

        egui::Panel::top("header")
            .exact_size(theme::HEADER_H)
            .frame(egui::Frame::NONE.inner_margin(egui::Margin {
                left: theme::MARGIN_X as i8,
                right: 16,
                top: 8,
                bottom: 0,
            }))
            .show_separator_line(false)
            .show(ui, |ui| self.header_ui(ui));

        egui::Panel::bottom("footer")
            .exact_size(theme::FOOTER_H)
            .frame(egui::Frame::NONE.inner_margin(egui::Margin {
                left: theme::MARGIN_X as i8,
                right: theme::MARGIN_X as i8,
                top: 0,
                bottom: 12,
            }))
            .show_separator_line(false)
            .show(ui, |ui| self.footer_ui(ui));

        egui::CentralPanel::no_frame()
            .frame(egui::Frame::NONE.inner_margin(egui::Margin {
                left: theme::MARGIN_X as i8,
                right: theme::MARGIN_X as i8,
                top: 2,
                bottom: 2,
            }))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if self.search.open {
                            self.search_ui(ui);
                        } else {
                            self.weather_ui(ui);
                        }
                        if let Some(notice) = &self.notice {
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(notice.as_str())
                                    .font(theme::inter_regular(10.5))
                                    .color(theme::TEXT_SECONDARY),
                            );
                        }
                    });
            });
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        Color32::TRANSPARENT.to_normalized_gamma_f32()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weather::{CurrentWeather, DailyForecast, SimpleDate};

    fn sample_forecast() -> Forecast {
        let first = SimpleDate::parse("2026-12-15").expect("fecha valida");
        Forecast {
            timezone: "America/Santiago".to_owned(),
            current: CurrentWeather {
                temperature_c: 20.5,
                apparent_c: 21.0,
                code: 0,
                is_day: true,
            },
            daily: vec![DailyForecast {
                date: first,
                code: 0,
                temp_min_c: 10.0,
                temp_max_c: 24.0,
            }],
        }
    }

    fn sample_error() -> ApiError {
        ApiError {
            kind: api::ApiErrorKind::Network,
            message: "No se pudo conectar con Open-Meteo. Revisa tu conexión.".to_owned(),
        }
    }

    #[test]
    fn success_replaces_data() {
        let now = Instant::now();
        let mut state = ForecastState::default();
        assert_eq!(state.phase, LoadPhase::Idle);
        apply_forecast_result(&mut state, Ok(sample_forecast()), now);
        assert_eq!(state.phase, LoadPhase::Ready);
        assert!(state.data.is_some());
        assert_eq!(state.fetched_at, Some(now));
        assert_eq!(state.data.as_ref().map(|data| data.daily.len()), Some(1));
    }

    #[test]
    fn error_preserves_last_forecast() {
        let first = Instant::now();
        let mut state = ForecastState::default();
        apply_forecast_result(&mut state, Ok(sample_forecast()), first);
        let later = first + Duration::from_secs(120);
        apply_forecast_result(&mut state, Err(sample_error()), later);
        assert!(matches!(state.phase, LoadPhase::Error { .. }));
        assert!(state.data.is_some());
        assert_eq!(state.fetched_at, Some(first));
    }

    #[test]
    fn stale_request_id_ignored() {
        assert!(is_active_request(Some(7), 7));
        assert!(!is_active_request(Some(7), 6));
        assert!(!is_active_request(None, 7));
    }

    #[test]
    fn geocode_results_and_errors() {
        let mut search = SearchState::default();
        apply_geocode_result(&mut search, Ok(Vec::new()));
        assert_eq!(search.phase, SearchPhase::Empty);
        apply_geocode_result(&mut search, Err(sample_error()));
        assert!(matches!(search.phase, SearchPhase::Error(_)));
        assert!(search.results.is_empty());
    }

    #[test]
    fn automatic_refresh_interval_is_ten_minutes() {
        assert_eq!(AUTO_REFRESH_INTERVAL, Duration::from_secs(600));
        assert_eq!(SEARCH_DEBOUNCE, Duration::from_millis(350));
        assert_eq!(MIN_SEARCH_CHARS, 2);
        assert_eq!(CHAR_LIMIT, 80);
    }
}
