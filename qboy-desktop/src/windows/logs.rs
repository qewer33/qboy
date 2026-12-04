use eframe::egui;
use qboy_core::QBoy;

use crate::{debug::DebugState, windows::Window};

pub struct LogsWindow {
    open: bool,
    logs_str: String,
}

impl Default for LogsWindow {
    fn default() -> Self {
        Self {
            open: true,
            logs_str: String::new(),
        }
    }
}

impl Window for LogsWindow {
    fn show(
        &mut self,
        ctx: &egui::Context,
        _boy: &QBoy,
        debug: &DebugState,
    ) -> Option<crate::app::QBoyAppAction> {
        if !self.open {
            return None;
        }

        if debug.logs.len() > self.logs_str.lines().count() {
            if let Some(log) = debug.logs.last() {
                self.logs_str.push_str(format!("{log}\n").as_str());
            }
        }

        egui::Window::new("📄 Logs")
            .open(&mut self.open)
            .min_width(550.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(150.0)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        ui.add_enabled(
                            false,
                            egui::TextEdit::multiline(&mut self.logs_str)
                                .desired_width(ui.available_width()),
                        );
                    });
            });

        None
    }
}
