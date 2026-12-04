use eframe::egui;
use egui_extras::{Column, TableBuilder};
use qboy_core::{QBoy, mem::Mem};

use crate::{app::QBoyAppAction, debug::DebugState, windows::Window};

pub struct MemViewWindow {
    pub open: bool,
    goto_addr_buf: String,
    goto_addr_scroll: Option<usize>,
}

impl Default for MemViewWindow {
    fn default() -> Self {
        Self {
            open: true,
            goto_addr_buf: String::new(),
            goto_addr_scroll: None,
        }
    }
}

impl Window for MemViewWindow {
    fn show(
        &mut self,
        ctx: &egui::Context,
        boy: &QBoy,
        _debug: &DebugState,
    ) -> Option<QBoyAppAction> {
        if !self.open {
            return None;
        }

        let mut action: Option<QBoyAppAction> = None;

        egui::Window::new("🗄️ Memory View")
            .open(&mut self.open)
            .min_width(550.0)
            .min_height(300.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let goto_addr = ui.add(
                        egui::TextEdit::singleline(&mut self.goto_addr_buf)
                            .hint_text("Address")
                            .desired_width(100.0),
                    );
                    if ui.button("Go").clicked() {
                        let clean_text = self.goto_addr_buf.trim().trim_start_matches("0x");
                        if let Ok(addr) = u16::from_str_radix(clean_text, 16) {
                            // Calculate which row contains this byte address
                            let target_row = (addr as usize) / 16;
                            self.goto_addr_scroll = Some(target_row);
                        }
                    }
                });
                ui.separator();

                let height = ui.available_height();
                let scroll_target = self.goto_addr_scroll.take();

                let mut table = TableBuilder::new(ui)
                    .striped(true)
                    .max_scroll_height(height)
                    .id_salt("trace_table")
                    .column(Column::exact(60.0)) // address
                    .columns(Column::exact(30.0), 16); // 16 bytes

                if let Some(i) = scroll_target {
                    table = table.scroll_to_row(i, Some(egui::Align::TOP));
                }

                table
                    .header(20.0, |mut header| {
                        header.col(|ui| {
                            ui.strong("ADDRESS");
                        });
                        for i in 0..16 {
                            header.col(|ui| {
                                ui.strong(format!("+{:X}", i));
                            });
                        }
                    })
                    .body(|body| {
                        let row_height = 18.0;
                        let num_rows = 0x1000; // full qboy memory

                        body.rows(row_height, num_rows, |mut row| {
                            let row_index = row.index();

                            let start_addr = row_index * 16;

                            row.col(|ui| {
                                ui.label(format!("{:04X}", start_addr));
                            });

                            for i in 0..16 {
                                let addr = (start_addr + i) as u16;
                                row.col(|ui| {
                                    ui.label(format!("{:02X}", boy.bus.read(addr)));
                                });
                            }
                        });
                    });
            });

        return action;
    }
}
