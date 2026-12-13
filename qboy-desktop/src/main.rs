use crate::app::QBoyApp;

use eframe::egui;

mod app;
mod audio;
mod config;
mod debug;
mod widgets;
mod windows;

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 720.0])
            .with_maximized(true),
        ..Default::default()
    };

    eframe::run_native(
        "qboy desktop",
        native_options,
        Box::new(|cc| Ok(Box::new(QBoyApp::new(cc)))),
    )
}
