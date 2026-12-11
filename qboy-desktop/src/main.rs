use crate::app::QBoyApp;

use eframe::egui;

mod app;
mod debug;
mod input;
mod widgets;
mod windows;
mod view;

fn main() -> eframe::Result {
    // let mut boy = QBoy::new();
    // boy.exec_cpu_test_rom(1);

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 720.0])
            .with_maximized(true),
        ..Default::default()
    };

    eframe::run_native(
        "qboy desktop",
        native_options,
        Box::new(|_cc| Ok(Box::<QBoyApp>::default())),
    )
}
