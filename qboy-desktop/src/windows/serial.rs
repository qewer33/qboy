use eframe::egui;
use qboy_core::QBoy;

use crate::windows::Window;

pub struct SerialWindow {
    open: bool,
}

impl Default for SerialWindow {
    fn default() -> Self {
        Self { open: true }
    }
}

impl Window for SerialWindow {
    fn show(
        &mut self,
        ctx: &egui::Context,
        boy: &QBoy,
        debug: &crate::debug::DebugState,
    ) -> Option<crate::app::QBoyAppAction> {
        if !self.open {
            return None;
        }

        let mut serial_str = match String::from_utf8(boy.serial_out()) {
            Ok(string) => string,
            Err(e) => "".to_string(),
        };

        egui::Window::new("📄 Serial Output")
            .open(&mut self.open)
            .min_width(550.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(150.0)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        ui.add_enabled(
                            false,
                            egui::TextEdit::multiline(&mut serial_str)
                                .desired_width(ui.available_width()),
                        );
                    });
            });

        None
    }
}
