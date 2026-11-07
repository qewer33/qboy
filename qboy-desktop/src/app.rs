use eframe::egui;
use qboy_core::QBoy;

use crate::windows::Windows;

#[derive(Default)]
pub struct QBoyApp {
    boy: QBoy,
    windows: Windows,
}

impl eframe::App for QBoyApp {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, frame: &mut eframe::Frame) {
        // central panel
        egui::CentralPanel::default().show_inside(ui, |ui| {});

        // display windows
        self.windows.cpu_window.show(ui, &self.boy);
        self.windows.test_roms_window.show(ui, &self.boy);
    }
}
