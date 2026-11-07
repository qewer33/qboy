use std::error::Error;

use qboy_core::QBoy;

use crate::app::QBoyApp;

use eframe::egui;

mod app;
mod windows;

fn main() -> eframe::Result {
    // let mut boy = QBoy::new();
    // boy.exec_cpu_test_rom(1);

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([720.0, 720.0]), // Set default window size
        ..Default::default()
    };

    eframe::run_native(
        "qboy desktop",
        native_options,
        Box::new(|_cc| Ok(Box::<QBoyApp>::default())),
    )
}
