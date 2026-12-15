//! Ductile Weather: widget meteorologico de escritorio para Windows.
//!
//! Un unico crate binario sin runtime async. `main` carga la configuracion,
//! crea la ventana flotante de 380x560 sin decoraciones y transparente, y cede
//! el control a `DuctileApp`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod app;
mod config;
mod icons;
mod theme;
mod weather;

/// Reexport de egui para que todos los modulos compartan la misma version.
pub use eframe::egui;

use egui::{ViewportBuilder, WindowLevel};

fn main() -> eframe::Result {
    let (configuration, warning) = config::load();

    let level = if configuration.always_on_top {
        WindowLevel::AlwaysOnTop
    } else {
        WindowLevel::Normal
    };

    let viewport = ViewportBuilder::default()
        .with_title("Ductile Weather")
        .with_inner_size(theme::WINDOW_SIZE)
        .with_min_inner_size(theme::WINDOW_SIZE)
        .with_max_inner_size(theme::WINDOW_SIZE)
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(false)
        .with_window_level(level);

    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Glow,
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "Ductile Weather",
        options,
        Box::new(move |creation_context| {
            theme::apply_theme(&creation_context.egui_ctx);
            Ok(Box::new(app::DuctileApp::new(
                creation_context,
                configuration,
                warning,
            )))
        }),
    )
}
