use std::path::{Path, PathBuf};

use qboy_core::QBoy;

use crate::{app::QBoyAppAction, windows::Window};

pub struct CartridgeWindow {
    open: bool,
    cart_path: Option<PathBuf>,
}

impl Default for CartridgeWindow {
    fn default() -> Self {
        Self {
            open: true,
            cart_path: None,
        }
    }
}

impl Window for CartridgeWindow {
    fn show(
        &mut self,
        ctx: &egui::Context,
        boy: &QBoy,
        debug: &crate::debug::DebugState,
    ) -> Option<QBoyAppAction> {
        if !self.open {
            return None;
        }

        let mut action: Option<QBoyAppAction> = None;

        egui::Window::new("💾 Cartridge")
            .open(&mut self.open)
            .auto_sized()
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        if ui.button("📂 Load ROM File").clicked() {
                            self.cart_path = rfd::FileDialog::new().pick_file();
                            if let Some(path) = self.cart_path.clone() {
                                action = Some(QBoyAppAction::LoadCartridge(path));
                            }
                        }
                        if ui.button("📂 Unload").clicked() {
                            self.cart_path = None;
                            action = Some(QBoyAppAction::UnloadCartridge);
                        }
                    });

                    egui::Grid::new("cpu_properties")
                        .num_columns(2)
                        .spacing([30.0, 10.0])
                        .striped(true)
                        .min_col_width(115.0)
                        .show(ui, |ui| {
                            ui.label("file");
                            if let Some(path) = self.cart_path.clone() {
                                if let Some(filename) = path.file_name().and_then(|s| s.to_str()) {
                                    ui.label(format!("{filename}"));
                                }
                            } else {
                                ui.label(format!(""));
                            }
                            ui.end_row();

                            ui.label("title");
                            ui.label(boy.bus.cartridge.title.clone());
                            ui.end_row();

                            ui.label("MBC type");
                            ui.label(format!("{:#?}", boy.bus.cartridge.mbc));
                            ui.end_row();
                        });
                });
            });

        return action;
    }
}
