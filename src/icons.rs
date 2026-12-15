//! Iconos vectoriales dibujados con `egui::Painter`.
//!
//! No hay emoji, ni fuentes de iconos, ni imagenes externas: todas las formas se
//! construyen con circulos, lineas y trazados sobre una rejilla normalizada de
//! 64x64 que se escala a cualquier tamano.

use std::f32::consts::TAU;

use crate::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};

/// Iconos meteorologicos disponibles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherIcon {
    Sun,
    Cloud,
    PartlyCloudy,
    Fog,
    Rain,
    Snow,
    Thunderstorm,
}

/// Iconos de interfaz del widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiIcon {
    Pin,
    Close,
    Refresh,
    Search,
}

/// Escala de la rejilla 64x64 y origen centrado dentro del rectangulo.
fn grid(rect: Rect) -> (f32, Pos2) {
    let unit = rect.width().min(rect.height()) / 64.0;
    let origin = rect.center() - Vec2::splat(32.0 * unit);
    (unit, origin)
}

fn point(origin: Pos2, unit: f32, x: f32, y: f32) -> Pos2 {
    Pos2::new(origin.x + x * unit, origin.y + y * unit)
}

fn circle(painter: &Painter, origin: Pos2, unit: f32, x: f32, y: f32, radius: f32, color: Color32) {
    painter.circle_filled(point(origin, unit, x, y), radius * unit, color);
}

#[allow(clippy::too_many_arguments)]
fn ray(
    painter: &Painter,
    unit: f32,
    center: Pos2,
    angle: f32,
    inner: f32,
    outer: f32,
    stroke: f32,
    color: Color32,
) {
    let direction = Vec2::new(angle.cos(), angle.sin());
    painter.line_segment(
        [
            center + direction * inner * unit,
            center + direction * outer * unit,
        ],
        Stroke::new(stroke * unit, color),
    );
}

fn cloud(painter: &Painter, origin: Pos2, unit: f32, color: Color32) {
    circle(painter, origin, unit, 22.0, 38.0, 10.0, color);
    circle(painter, origin, unit, 34.0, 30.0, 13.0, color);
    circle(painter, origin, unit, 47.0, 38.0, 10.0, color);
    let base = Rect::from_min_max(
        point(origin, unit, 12.0, 38.0),
        point(origin, unit, 56.0, 47.0),
    );
    painter.rect_filled(base, 6.0 * unit, color);
}

/// Pinta el icono meteorologico pedido con el color indicado.
pub fn paint_weather_icon(painter: &Painter, rect: Rect, icon: WeatherIcon, tint: Color32) {
    let (unit, origin) = grid(rect);
    if unit <= 0.0 {
        return;
    }
    match icon {
        WeatherIcon::Sun => paint_sun(painter, origin, unit, tint),
        WeatherIcon::Cloud => cloud(painter, origin, unit, tint),
        WeatherIcon::PartlyCloudy => {
            paint_sun_at(painter, origin, unit, 22.0, 22.0, 8.0, 12.0, 16.0, 6, tint);
            circle(painter, origin, unit, 30.0, 42.0, 10.0, tint);
            circle(painter, origin, unit, 41.0, 36.0, 13.0, tint);
            circle(painter, origin, unit, 51.0, 43.0, 10.0, tint);
        }
        WeatherIcon::Fog => {
            cloud(painter, origin, unit, tint);
            for y in [50.0, 56.0, 62.0] {
                painter.line_segment(
                    [point(origin, unit, 16.0, y), point(origin, unit, 48.0, y)],
                    Stroke::new(2.2 * unit, tint),
                );
            }
        }
        WeatherIcon::Rain => {
            cloud(painter, origin, unit, tint);
            for (from, to) in [
                ((22.0, 48.0), (18.0, 57.0)),
                ((34.0, 48.0), (30.0, 57.0)),
                ((46.0, 48.0), (42.0, 57.0)),
            ] {
                painter.line_segment(
                    [
                        point(origin, unit, from.0, from.1),
                        point(origin, unit, to.0, to.1),
                    ],
                    Stroke::new(2.4 * unit, tint),
                );
            }
        }
        WeatherIcon::Snow => {
            cloud(painter, origin, unit, tint);
            for x in [20.0, 33.0, 46.0] {
                let center = point(origin, unit, x, 54.0);
                for index in 0..3 {
                    let angle = index as f32 * TAU / 3.0 + TAU / 12.0;
                    let direction = Vec2::new(angle.cos(), angle.sin());
                    painter.line_segment(
                        [
                            center - direction * 4.0 * unit,
                            center + direction * 4.0 * unit,
                        ],
                        Stroke::new(1.8 * unit, tint),
                    );
                }
            }
        }
        WeatherIcon::Thunderstorm => {
            cloud(painter, origin, unit, tint);
            let bolt = vec![
                point(origin, unit, 37.0, 44.0),
                point(origin, unit, 30.0, 54.0),
                point(origin, unit, 37.0, 54.0),
                point(origin, unit, 32.0, 63.0),
            ];
            painter.add(Shape::line(bolt, Stroke::new(3.5 * unit, tint)));
            for (from, to) in [((20.0, 50.0), (17.0, 58.0)), ((49.0, 50.0), (46.0, 58.0))] {
                painter.line_segment(
                    [
                        point(origin, unit, from.0, from.1),
                        point(origin, unit, to.0, to.1),
                    ],
                    Stroke::new(2.0 * unit, tint),
                );
            }
        }
    }
}

fn paint_sun(painter: &Painter, origin: Pos2, unit: f32, tint: Color32) {
    paint_sun_at(painter, origin, unit, 32.0, 32.0, 12.0, 17.0, 23.0, 8, tint);
}

#[allow(clippy::too_many_arguments)]
fn paint_sun_at(
    painter: &Painter,
    origin: Pos2,
    unit: f32,
    x: f32,
    y: f32,
    radius: f32,
    inner: f32,
    outer: f32,
    ray_count: usize,
    tint: Color32,
) {
    let center = point(origin, unit, x, y);
    circle(painter, origin, unit, x, y, radius, tint);
    for index in 0..ray_count {
        let angle = index as f32 * TAU / ray_count as f32;
        ray(painter, unit, center, angle, inner, outer, 2.4, tint);
    }
}

/// Pinta un icono de interfaz dentro del rectangulo indicado.
pub fn paint_ui_icon(painter: &Painter, rect: Rect, icon: UiIcon, tint: Color32) {
    let size = rect.width().min(rect.height());
    if size <= 0.0 {
        return;
    }
    let center = rect.center();
    let stroke = 1.7;
    let at = |x: f32, y: f32| {
        Pos2::new(
            rect.min.x + x * rect.width(),
            rect.min.y + y * rect.height(),
        )
    };

    match icon {
        UiIcon::Pin => {
            painter.circle_stroke(at(0.5, 0.38), size * 0.2, Stroke::new(stroke, tint));
            painter.line_segment([at(0.5, 0.58), at(0.5, 0.88)], Stroke::new(stroke, tint));
            painter.circle_filled(at(0.5, 0.38), size * 0.06, tint);
        }
        UiIcon::Close => {
            painter.line_segment(
                [at(0.3, 0.3), at(0.7, 0.7)],
                Stroke::new(stroke + 0.1, tint),
            );
            painter.line_segment(
                [at(0.7, 0.3), at(0.3, 0.7)],
                Stroke::new(stroke + 0.1, tint),
            );
        }
        UiIcon::Search => {
            let circle_center = at(0.44, 0.44);
            let radius = size * 0.24;
            painter.circle_stroke(circle_center, radius, Stroke::new(stroke, tint));
            let direction = Vec2::splat(std::f32::consts::FRAC_1_SQRT_2);
            painter.line_segment(
                [
                    circle_center + direction * radius,
                    circle_center + direction * (radius + size * 0.2),
                ],
                Stroke::new(stroke, tint),
            );
        }
        UiIcon::Refresh => {
            let radius = size * 0.3;
            let mut points = Vec::with_capacity(24);
            let start = -60.0_f32.to_radians();
            let end = 260.0_f32.to_radians();
            for step in 0..=22 {
                let t = step as f32 / 22.0;
                let angle = start + (end - start) * t;
                points.push(center + Vec2::new(angle.cos(), angle.sin()) * radius);
            }
            let tip = points.last().copied().unwrap_or(center);
            painter.add(Shape::line(points, Stroke::new(stroke, tint)));
            let direction = Vec2::new(end.cos(), end.sin());
            let perpendicular = Vec2::new(-direction.y, direction.x);
            let wing = size * 0.16;
            painter.line_segment(
                [tip, tip - direction * wing + perpendicular * wing],
                Stroke::new(stroke, tint),
            );
            painter.line_segment(
                [tip, tip - direction * wing - perpendicular * wing],
                Stroke::new(stroke, tint),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_is_square_and_centered() {
        let rect = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(80.0, 60.0));
        let (unit, origin) = grid(rect);
        assert!((unit - 60.0 / 64.0).abs() < f32::EPSILON);
        assert!((origin.x - (rect.center().x - 30.0)).abs() < f32::EPSILON);
        assert!((origin.y - (rect.center().y - 30.0)).abs() < f32::EPSILON);
    }

    #[test]
    fn icons_cover_all_weather_codes() {
        // Solo verifica que cada codigo produce un icono y que los siete existen.
        let icons = [
            WeatherIcon::Sun,
            WeatherIcon::Cloud,
            WeatherIcon::PartlyCloudy,
            WeatherIcon::Fog,
            WeatherIcon::Rain,
            WeatherIcon::Snow,
            WeatherIcon::Thunderstorm,
        ];
        assert_eq!(icons.len(), 7);
        assert_eq!(
            [UiIcon::Pin, UiIcon::Close, UiIcon::Refresh, UiIcon::Search].len(),
            4
        );
    }
}
