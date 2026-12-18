//! Paleta, tipografia Inter embebida, estilos y helpers de pintado.
//!
//! Este modulo no conoce Open-Meteo ni el estado de red: solo colores,
//! constantes de layout y primitivas visuales reutilizables.

use std::sync::Arc;

use crate::egui::text::{LayoutJob, TextFormat};
use crate::egui::{
    Align, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Painter,
    Pos2, Rect, Response, Sense, Stroke, Style, TextStyle, Ui, Vec2, Visuals,
};

use crate::egui;
use crate::egui::style::ScrollStyle;
use crate::icons::{self, UiIcon};

/// Tinta nocturna superior.
pub const BG_TOP: Color32 = Color32::from_rgb(0x1B, 0x17, 0x30);
/// Tinta nocturna inferior.
pub const BG_BOTTOM: Color32 = Color32::from_rgb(0x2A, 0x21, 0x42);
/// Acento rosa pastel.
pub const PINK: Color32 = Color32::from_rgb(0xFF, 0xC2, 0xD9);
/// Acento celeste pastel.
pub const SKY: Color32 = Color32::from_rgb(0xA9, 0xDC, 0xF7);
/// Acento purpura pastel.
pub const PURPLE: Color32 = Color32::from_rgb(0xC3, 0xB0, 0xF5);
/// Texto principal.
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xF7, 0xF3, 0xFA);
/// Texto secundario (blanco al 71 %).
pub const TEXT_SECONDARY: Color32 = Color32::from_rgba_premultiplied(180, 180, 180, 180);
/// Separadores de 1 px al 10 % de blanco.
pub const SEPARATOR: Color32 = Color32::from_rgba_premultiplied(26, 26, 26, 26);

/// Tamano de la temperatura del heroe.
pub const TEMP_SIZE: f32 = 68.0;
/// Tracking negativo de la temperatura.
pub const TEMP_TRACKING: f32 = -1.5;
/// Margen horizontal del layout.
pub const MARGIN_X: f32 = 20.0;
/// Alto del panel superior.
pub const HEADER_H: f32 = 52.0;
/// Alto del panel inferior.
pub const FOOTER_H: f32 = 44.0;
/// Alto del bloque del heroe.
pub const HERO_H: f32 = 124.0;
/// Alto de cada fila del pronostico.
pub const ROW_H: f32 = 44.0;
/// Radio de las esquinas de la ventana.
pub const WINDOW_RADIUS: f32 = 18.0;
/// Radio de los controles.
pub const CONTROL_RADIUS: u8 = 10;
/// Duracion de la animacion de hover.
pub const HOVER_TIME: f32 = 0.12;
/// Tamano de los epigrafes de seccion.
pub const SECTION_SIZE: f32 = 11.5;
/// Tamano de la ventana.
pub const WINDOW_SIZE: [f32; 2] = [380.0, 560.0];

const INTER_REGULAR: &str = "inter_regular";
const INTER_MEDIUM: &str = "inter_medium";
const INTER_SEMIBOLD: &str = "inter_semibold";
const FALLBACK_FAMILY: &str = "Ubuntu-Light";

/// Fuente Inter Regular para el cuerpo.
pub fn inter_regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(INTER_REGULAR.into()))
}

/// Fuente Inter Medium para etiquetas y epigrafes.
pub fn inter_medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(INTER_MEDIUM.into()))
}

/// Fuente Inter SemiBold para cifras destacadas.
pub fn inter_semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(INTER_SEMIBOLD.into()))
}

/// Registra las tres variantes de Inter con Ubuntu-Light como respaldo.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let faces: [(&str, &'static [u8]); 3] = [
        (
            INTER_REGULAR,
            include_bytes!("../assets/fonts/Inter-Regular.ttf"),
        ),
        (
            INTER_MEDIUM,
            include_bytes!("../assets/fonts/Inter-Medium.ttf"),
        ),
        (
            INTER_SEMIBOLD,
            include_bytes!("../assets/fonts/Inter-SemiBold.ttf"),
        ),
    ];
    for (name, bytes) in faces {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
        fonts.families.insert(
            FontFamily::Name(name.into()),
            vec![name.to_owned(), FALLBACK_FAMILY.to_owned()],
        );
    }
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, INTER_REGULAR.to_owned());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .push(INTER_REGULAR.to_owned());
    ctx.set_fonts(fonts);
}

/// Aplica la paleta nocturna y los espaciados del widget.
pub fn apply_style(style: &mut Style) {
    let mut visuals = Visuals::dark();
    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.window_fill = Color32::TRANSPARENT;
    visuals.extreme_bg_color = Color32::from_white_alpha(10);
    visuals.faint_bg_color = Color32::from_white_alpha(8);
    visuals.override_text_color = Some(TEXT_PRIMARY);
    visuals.hyperlink_color = SKY;
    visuals.selection.bg_fill = PURPLE.gamma_multiply(0.55);
    visuals.selection.stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.window_corner_radius = CornerRadius::same(16);
    visuals.menu_corner_radius = CornerRadius::same(16);
    visuals.window_stroke = Stroke::new(1.0, Color32::from_white_alpha(14));
    visuals.widgets.noninteractive.bg_fill = Color32::TRANSPARENT;
    visuals.widgets.noninteractive.weak_bg_fill = Color32::TRANSPARENT;
    visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;
    visuals.widgets.inactive.bg_fill = Color32::from_white_alpha(10);
    visuals.widgets.inactive.weak_bg_fill = Color32::from_white_alpha(10);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(CONTROL_RADIUS);
    visuals.widgets.hovered.bg_fill = Color32::from_white_alpha(20);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_white_alpha(20);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(CONTROL_RADIUS);
    visuals.widgets.active.bg_fill = Color32::from_white_alpha(28);
    visuals.widgets.active.weak_bg_fill = Color32::from_white_alpha(28);
    visuals.widgets.active.corner_radius = CornerRadius::same(CONTROL_RADIUS);
    visuals.widgets.open.corner_radius = CornerRadius::same(CONTROL_RADIUS);
    style.visuals = visuals;
    style.animation_time = HOVER_TIME;
    style.spacing.item_spacing = Vec2::splat(8.0);
    style.spacing.button_padding = Vec2::new(10.0, 5.0);
    style.spacing.scroll = ScrollStyle::floating();
    style
        .text_styles
        .insert(TextStyle::Body, inter_regular(13.0));
    style
        .text_styles
        .insert(TextStyle::Button, inter_medium(12.5));
    style
        .text_styles
        .insert(TextStyle::Small, inter_regular(10.5));
    style
        .text_styles
        .insert(TextStyle::Heading, inter_medium(15.0));
}

/// Instala fuentes y estilos oscuros en el contexto de egui.
pub fn apply_theme(ctx: &egui::Context) {
    install_fonts(ctx);
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.all_styles_mut(apply_style);
}

fn gradient_color(rect: Rect, position: Pos2) -> Color32 {
    let height = rect.height().max(0.001);
    let t = ((position.y - rect.top()) / height).clamp(0.0, 1.0);
    BG_TOP.lerp_to_gamma(BG_BOTTOM, t)
}

/// Inset horizontal que produce el contorno redondeado en una fila concreta.
fn corner_inset(rect: Rect, radius: f32, y: f32) -> f32 {
    let radius = radius
        .max(0.0)
        .min(rect.width() * 0.5)
        .min(rect.height() * 0.5);
    if radius <= 0.0 {
        return 0.0;
    }
    let distance = if y < rect.top() + radius {
        (rect.top() + radius) - y
    } else if y > rect.bottom() - radius {
        y - (rect.bottom() - radius)
    } else {
        return 0.0;
    };
    let distance = distance.clamp(0.0, radius);
    let inside = (radius * radius - distance * distance).max(0.0).sqrt();
    radius - inside
}

/// Dibuja el fondo redondeado con degradado vertical.
///
/// Se compone de una base redondeada y bandas horizontales de color calculado:
/// no usa mallas propias para que el resultado sea identico en cualquier GPU.
pub fn paint_window_background(painter: &Painter, rect: Rect) {
    if rect.width() <= 2.0 || rect.height() <= 2.0 {
        return;
    }
    let radius = WINDOW_RADIUS;
    painter.rect_filled(rect, CornerRadius::same(radius as u8), BG_TOP);

    let band_height = 4.0_f32;
    let bands = ((rect.height() / band_height).ceil() as usize).max(1);
    let step = rect.height() / bands as f32;
    let inner_radius = (radius - 1.0).max(0.0);
    for index in 0..bands {
        let top = rect.top() + index as f32 * step;
        let middle = top + step * 0.5;
        let inset = corner_inset(rect.shrink(1.0), inner_radius, middle).max(0.6);
        let band = Rect::from_min_max(
            Pos2::new(rect.left() + inset, top),
            Pos2::new(rect.right() - inset, top + step + 0.5),
        );
        painter.rect_filled(
            band,
            CornerRadius::ZERO,
            gradient_color(rect, Pos2::new(rect.left(), middle)),
        );
    }
}

/// Halo suave de circulos concentricos tras el heroe.
pub fn paint_halo(painter: &Painter, center: Pos2, radius: f32) {
    const RINGS: usize = 32;
    for index in 0..RINGS {
        let t = index as f32 / (RINGS - 1) as f32;
        let ring_radius = radius * (1.0 - 0.86 * t);
        let alpha = (1.0 + 3.0 * t) as u8;
        painter.circle_filled(
            center,
            ring_radius,
            PURPLE.gamma_multiply(alpha as f32 / 255.0),
        );
    }
}

/// Resultado de repartir un texto en cifras tabulares.
#[derive(Debug, Clone, PartialEq)]
pub struct TabularLayout {
    /// Posicion x de cada glifo respecto al inicio del texto.
    pub positions: Vec<f32>,
    /// Ancho total ocupado por el texto.
    pub width: f32,
}

/// Calcula posiciones con cifras tabulares: cada digito ocupa una celda de
/// ancho `cell_width` y su glifo se centra en ella; el resto de caracteres
/// conserva su avance. `tracking` se suma entre caracteres consecutivos.
///
/// `chars` trae cada caracter con su avance real en la fuente. Separar el
/// calculo del pintado permite probarlo sin contexto grafico.
pub fn tabular_positions(chars: &[(char, f32)], cell_width: f32, tracking: f32) -> TabularLayout {
    let mut positions = Vec::with_capacity(chars.len());
    let mut cursor = 0.0_f32;
    for (index, &(ch, advance)) in chars.iter().enumerate() {
        if ch.is_ascii_digit() {
            let cell = cell_width.max(advance);
            positions.push(cursor + (cell - advance) * 0.5);
            cursor += cell;
        } else {
            positions.push(cursor);
            cursor += advance;
        }
        if index + 1 < chars.len() {
            cursor += tracking;
        }
    }
    TabularLayout {
        positions,
        width: cursor,
    }
}

/// Mide avances de cada caracter y la celda tabular de los digitos.
fn measure_chars(painter: &Painter, font: &FontId, chars: &[char]) -> (Vec<f32>, f32) {
    painter.ctx().fonts_mut(|fonts| {
        let cell = ('0'..='9')
            .map(|digit| fonts.glyph_width(font, digit))
            .fold(0.0_f32, f32::max);
        let advances: Vec<f32> = chars
            .iter()
            .map(|&ch| fonts.glyph_width(font, ch))
            .collect();
        (advances, cell)
    })
}

/// Pinta un texto con cifras tabulares y color por caracter.
fn paint_tabular_run(
    painter: &Painter,
    anchor: Pos2,
    align: Align2,
    text: &str,
    font: FontId,
    tracking: f32,
    color_of: impl Fn(usize, usize) -> Color32,
) -> Rect {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return Rect::NOTHING;
    }
    let total = chars.len();
    let measured = {
        let (advances, cell) = measure_chars(painter, &font, &chars);
        let pairs: Vec<(char, f32)> = chars.iter().copied().zip(advances).collect();
        tabular_positions(&pairs, cell, tracking)
    };
    let start_x = match align.x() {
        Align::Min => anchor.x,
        Align::Center => anchor.x - measured.width * 0.5,
        Align::Max => anchor.x - measured.width,
    };
    let vertical = match align.y() {
        Align::Min => Align2::LEFT_TOP,
        Align::Center => Align2::LEFT_CENTER,
        Align::Max => Align2::LEFT_BOTTOM,
    };
    let mut bounds = Rect::NOTHING;
    for (index, (ch, x)) in chars.iter().zip(measured.positions.iter()).enumerate() {
        let color = color_of(index, total);
        let rect = painter.text(
            Pos2::new(start_x + x, anchor.y),
            vertical,
            *ch,
            font.clone(),
            color,
        );
        bounds = bounds.union(rect);
    }
    bounds
}

/// Pinta texto en un color con cifras tabulares (digitos en celdas iguales).
pub fn paint_tabular_text(
    painter: &Painter,
    anchor: Pos2,
    align: Align2,
    text: &str,
    font: FontId,
    color: Color32,
) -> Rect {
    paint_tabular_run(painter, anchor, align, text, font, 0.0, |_, _| color)
}

/// Recorta una lista de glifos con `…` hasta que quepa en `max_width`.
fn truncate_pairs(
    pairs: &[(char, f32)],
    cell_width: f32,
    ellipsis_advance: f32,
    max_width: f32,
) -> Vec<(char, f32)> {
    if tabular_positions(pairs, cell_width, 0.0).width <= max_width {
        return pairs.to_vec();
    }
    let mut keep = pairs.len();
    while keep > 0 {
        keep -= 1;
        let mut trial = pairs[..keep].to_vec();
        trial.push(('…', ellipsis_advance));
        if tabular_positions(&trial, cell_width, 0.0).width <= max_width {
            return trial;
        }
    }
    vec![('…', ellipsis_advance)]
}

/// Pinta texto tabular en `max_width`; si no cabe, recorta con `…`.
pub fn paint_tabular_text_elided(
    painter: &Painter,
    anchor: Pos2,
    align: Align2,
    text: &str,
    font: FontId,
    color: Color32,
    max_width: f32,
) -> Rect {
    let chars: Vec<char> = text.chars().collect();
    let (advances, cell) = measure_chars(painter, &font, &chars);
    let pairs: Vec<(char, f32)> = chars.iter().copied().zip(advances).collect();
    let rendered = if tabular_positions(&pairs, cell, 0.0).width <= max_width {
        text.to_owned()
    } else {
        let ellipsis = measure_chars(painter, &font, &['…'])
            .0
            .first()
            .copied()
            .unwrap_or(0.0);
        truncate_pairs(&pairs, cell, ellipsis, max_width)
            .into_iter()
            .map(|(ch, _)| ch)
            .collect()
    };
    paint_tabular_text(painter, anchor, align, &rendered, font, color)
}

/// Pinta texto con degradado por caracter y cifras tabulares.
pub fn paint_tabular_gradient_text(
    painter: &Painter,
    position: Pos2,
    text: &str,
    font: FontId,
    from: Color32,
    to: Color32,
    tracking: f32,
) -> Rect {
    paint_tabular_run(
        painter,
        position,
        Align2::LEFT_TOP,
        text,
        font,
        tracking,
        |index, total| {
            let divisor = total.saturating_sub(1).max(1) as f32;
            let t = (index as f32 / divisor).clamp(0.0, 1.0);
            from.lerp_to_gamma(to, t)
        },
    )
}

/// Epigrafe de seccion: 11 px, Medium, mayusculas y tracking positivo.
pub fn section_heading(ui: &mut Ui, text: &str) {
    ui.add_space(6.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 14.0), Sense::hover());
    let mut job = LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    job.append(
        text,
        0.0,
        TextFormat {
            font_id: inter_medium(SECTION_SIZE),
            extra_letter_spacing: 1.4,
            color: TEXT_SECONDARY,
            ..Default::default()
        },
    );
    let painter = ui.painter();
    let galley = painter.layout_job(job);
    let position = Pos2::new(rect.left(), rect.center().y - galley.size().y * 0.5);
    painter.galley(position, galley, TEXT_SECONDARY);
}

/// Separador de 1 px con el alfa de la paleta.
pub fn separator(ui: &mut Ui) {
    ui.add_space(4.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::ZERO, SEPARATOR);
}

/// Boton de icono de 28x28 con hover animado a 120 ms.
pub fn icon_button(ui: &mut Ui, icon: UiIcon, tooltip: &str) -> bool {
    let enabled = ui.is_enabled();
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
    let progress =
        ui.ctx()
            .animate_bool_with_time(response.id, response.hovered() && enabled, HOVER_TIME);
    let alpha = (8.0 + 26.0 * progress) as u8;
    ui.painter().rect_filled(
        rect,
        CornerRadius::same(CONTROL_RADIUS),
        Color32::from_white_alpha(alpha),
    );
    let tint = if enabled {
        TEXT_PRIMARY
    } else {
        Color32::from_white_alpha(70)
    };
    icons::paint_ui_icon(ui.painter(), rect.shrink(6.0), icon, tint);
    response.on_hover_text(tooltip).clicked()
}

/// Boton compacto de 28x28 con etiqueta: misma forma que los botones de icono.
pub fn badge_button(ui: &mut Ui, label: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
    let progress = ui
        .ctx()
        .animate_bool_with_time(response.id, response.hovered(), HOVER_TIME);
    let fill = Color32::from_white_alpha((8.0 + 26.0 * progress) as u8);
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(CONTROL_RADIUS), fill);
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        inter_medium(11.5),
        TEXT_PRIMARY,
    );
    response
}

/// Boton compacto de texto (reintentar).
pub fn pill_button(ui: &mut Ui, label: &str) -> Response {
    let width = (label.chars().count() as f32 * 8.0 + 22.0).max(40.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 26.0), Sense::click());
    let progress = ui
        .ctx()
        .animate_bool_with_time(response.id, response.hovered(), HOVER_TIME);
    let fill = Color32::from_white_alpha((8.0 + 24.0 * progress) as u8);
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(CONTROL_RADIUS), fill);
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        inter_medium(11.5),
        TEXT_PRIMARY,
    );
    response
}

/// Barra de rango semanal: pista tenue y segmento purpura a celeste.
pub fn range_bar(
    painter: &Painter,
    rect: Rect,
    minimum: f64,
    maximum: f64,
    week_min: f64,
    week_max: f64,
) {
    let thickness = 5.0_f32.min(rect.height()).max(2.0);
    let track = Rect::from_center_size(rect.center(), Vec2::new(rect.width(), thickness));
    painter.rect_filled(track, CornerRadius::same(3), Color32::from_white_alpha(38));

    let span = (week_max - week_min).max(0.001);
    let start = ((minimum - week_min) / span).clamp(0.0, 1.0) as f32;
    let end = ((maximum - week_min) / span).clamp(0.0, 1.0) as f32;
    let x_start = track.left() + track.width() * start;
    let x_end = (track.left() + track.width() * end)
        .max(x_start + 4.0)
        .min(track.right());

    const SLICES: usize = 18;
    let total = (x_end - x_start).max(1.0);
    for index in 0..SLICES {
        let t0 = index as f32 / SLICES as f32;
        let t1 = (index + 1) as f32 / SLICES as f32;
        let color = PURPLE.lerp_to_gamma(SKY, (t0 + t1) * 0.5);
        let left = x_start + total * t0;
        let right = (x_start + total * t1 + 0.4).min(x_end);
        painter.rect_filled(
            Rect::from_min_max(
                Pos2::new(left, track.top()),
                Pos2::new(right, track.bottom()),
            ),
            CornerRadius::ZERO,
            color,
        );
    }
}

/// Fondo redondeado semitransparente para tarjetas y avisos.
pub fn card(painter: &Painter, rect: Rect, alpha: u8) {
    painter.rect_filled(
        rect,
        CornerRadius::same(14),
        Color32::from_white_alpha(alpha),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_matches_design() {
        assert_eq!(BG_TOP, Color32::from_rgb(0x1B, 0x17, 0x30));
        assert_eq!(BG_BOTTOM, Color32::from_rgb(0x2A, 0x21, 0x42));
        assert_eq!(PINK, Color32::from_rgb(0xFF, 0xC2, 0xD9));
        assert_eq!(SKY, Color32::from_rgb(0xA9, 0xDC, 0xF7));
        assert_eq!(PURPLE, Color32::from_rgb(0xC3, 0xB0, 0xF5));
        assert_eq!(TEXT_SECONDARY.a(), 180);
        assert_eq!(SEPARATOR.a(), 26);
    }

    #[test]
    fn layout_constants_match_design() {
        assert!((TEMP_SIZE - 68.0).abs() < f32::EPSILON);
        assert!((TEMP_TRACKING + 1.5).abs() < f32::EPSILON);
        assert!((MARGIN_X - 20.0).abs() < f32::EPSILON);
        assert!((HEADER_H - 52.0).abs() < f32::EPSILON);
        assert!((FOOTER_H - 44.0).abs() < f32::EPSILON);
        assert!((HERO_H - 124.0).abs() < f32::EPSILON);
        assert!((ROW_H - 44.0).abs() < f32::EPSILON);
        assert!((WINDOW_RADIUS - 18.0).abs() < f32::EPSILON);
        assert_eq!(WINDOW_SIZE, [380.0, 560.0]);
    }

    fn relative_luminance(rgb: [f32; 3]) -> f32 {
        let channel = |value: f32| {
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(rgb[0]) + 0.7152 * channel(rgb[1]) + 0.0722 * channel(rgb[2])
    }

    fn contrast_ratio(first: [f32; 3], second: [f32; 3]) -> f32 {
        let a = relative_luminance(first);
        let b = relative_luminance(second);
        let (high, low) = if a >= b { (a, b) } else { (b, a) };
        (high + 0.05) / (low + 0.05)
    }

    fn composite_over(background: Color32) -> [f32; 3] {
        let alpha = f32::from(TEXT_SECONDARY.a()) / 255.0;
        let mix = |foreground: u8, under: u8| {
            (f32::from(foreground) + f32::from(under) * (1.0 - alpha)) / 255.0
        };
        [
            mix(TEXT_SECONDARY.r(), background.r()),
            mix(TEXT_SECONDARY.g(), background.g()),
            mix(TEXT_SECONDARY.b(), background.b()),
        ]
    }

    fn as_rgb(color: Color32) -> [f32; 3] {
        [
            f32::from(color.r()) / 255.0,
            f32::from(color.g()) / 255.0,
            f32::from(color.b()) / 255.0,
        ]
    }

    #[test]
    fn tabular_positions_center_digits_in_equal_cells() {
        let chars = [('1', 6.0), ('0', 10.0), ('1', 6.0)];
        let layout = tabular_positions(&chars, 10.0, 0.0);
        assert_eq!(layout.positions, vec![2.0, 10.0, 22.0]);
        assert!((layout.width - 30.0).abs() < f32::EPSILON);
    }

    #[test]
    fn tabular_positions_keep_cell_centers_still() {
        let before = [('2', 8.0), ('4', 9.0)];
        let after = [('2', 8.0), ('5', 10.0)];
        let first = tabular_positions(&before, 10.0, 0.0);
        let second = tabular_positions(&after, 10.0, 0.0);
        assert!((first.width - second.width).abs() < f32::EPSILON);
        for (index, (position, advance)) in first.positions.iter().zip([8.0, 9.0]).enumerate() {
            let center = position + advance * 0.5;
            let other_advance = after[index].1;
            let other_center = second.positions[index] + other_advance * 0.5;
            assert!((center - other_center).abs() < f32::EPSILON);
        }
    }

    #[test]
    fn tabular_width_grows_one_cell_per_extra_digit() {
        let one = tabular_positions(&[('9', 8.0)], 10.0, 0.0);
        let two = tabular_positions(&[('1', 6.0), ('0', 10.0)], 10.0, 0.0);
        let three = tabular_positions(&[('1', 6.0), ('0', 10.0), ('0', 10.0)], 10.0, 0.0);
        assert!((two.width - one.width - 10.0).abs() < f32::EPSILON);
        assert!((three.width - two.width - 10.0).abs() < f32::EPSILON);
    }

    #[test]
    fn tabular_positions_apply_tracking_between_chars() {
        let chars = [('0', 10.0), ('0', 10.0)];
        let layout = tabular_positions(&chars, 10.0, -1.5);
        assert_eq!(layout.positions, vec![0.0, 8.5]);
        assert!((layout.width - 18.5).abs() < f32::EPSILON);
    }

    #[test]
    fn contrast_holds_over_cards_on_ink() {
        for base in [BG_TOP, BG_BOTTOM] {
            for card_alpha in [10_u8, 22, 28] {
                let card = Color32::from_white_alpha(card_alpha);
                let alpha = f32::from(card.a()) / 255.0;
                let overlay =
                    |under: u8, top: f32| (top * alpha + f32::from(under) * (1.0 - alpha)) / 255.0;
                let background = [
                    overlay(base.r(), f32::from(card.r())),
                    overlay(base.g(), f32::from(card.g())),
                    overlay(base.b(), f32::from(card.b())),
                ];
                let foreground = composite_over(base);
                let ratio = contrast_ratio(foreground, background);
                assert!(
                    ratio >= 4.5,
                    "contraste {ratio:.2} insuficiente sobre tarjeta alfa {card_alpha}"
                );
            }
        }
    }

    #[test]
    fn ellipsis_truncation_respects_width() {
        let pairs = [('A', 6.0), ('1', 10.0), ('2', 10.0), ('3', 10.0)];
        let full = truncate_pairs(&pairs, 10.0, 8.0, 100.0);
        assert_eq!(full.len(), 4);
        assert_eq!(full.last().map(|(ch, _)| *ch), Some('3'));
        let short = truncate_pairs(&pairs, 10.0, 8.0, 30.0);
        assert_eq!(short.last().map(|(ch, _)| *ch), Some('…'));
        let width = tabular_positions(&short, 10.0, 0.0).width;
        assert!(width <= 30.0);
        let tiny = truncate_pairs(&pairs, 10.0, 8.0, 5.0);
        assert_eq!(tiny, vec![('…', 8.0)]);
    }

    #[test]
    fn secondary_text_contrast_meets_aa_on_ink() {
        for background in [BG_TOP, BG_BOTTOM] {
            let foreground = composite_over(background);
            let ratio = contrast_ratio(foreground, as_rgb(background));
            assert!(
                ratio >= 4.5,
                "contraste {ratio:.2} insuficiente sobre {background:?}"
            );
        }
    }

    #[test]
    fn real_font_tabular_cells_are_equal() {
        let ctx = crate::egui::Context::default();
        install_fonts(&ctx);
        let full_output = ctx.run_pass(crate::egui::RawInput::default(), |ctx| {
            let font = inter_semibold(TEMP_SIZE);
            let cell = ctx.fonts_mut(|fonts| {
                ('0'..='9')
                    .map(|digit| fonts.glyph_width(&font, digit))
                    .fold(0.0_f32, f32::max)
            });
            assert!(cell > 0.0);
            let advances = |text: &str| -> Vec<(char, f32)> {
                text.chars()
                    .map(|ch| (ch, ctx.fonts_mut(|fonts| fonts.glyph_width(&font, ch))))
                    .collect()
            };
            let first = tabular_positions(&advances("24"), cell, 0.0);
            let second = tabular_positions(&advances("25"), cell, 0.0);
            assert!((first.width - second.width).abs() < 0.001);
            assert!((first.positions[1] - cell).abs() < 0.001);
            let widths = |text: &str| tabular_positions(&advances(text), cell, 0.0).width;
            let one = widths("9°");
            let two = widths("19°");
            let three = widths("100°");
            assert!((two - one - cell).abs() < 0.001);
            assert!((three - two - cell).abs() < 0.001);
            let narrowest = advances("0123456789")
                .into_iter()
                .map(|(_, advance)| advance)
                .fold(f32::INFINITY, f32::min);
            assert!(
                narrowest < cell,
                "Inter deberia tener digitos mas estrechos que la celda"
            );
        });
        full_output.drop_without_applying_deltas();
    }
}
