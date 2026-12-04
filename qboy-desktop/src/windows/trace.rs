use eframe::egui;
use egui_extras::{Column, TableBuilder};
use qboy_core::QBoy;

use crate::{app::QBoyAppAction, debug::DebugState, windows::Window};

pub struct TraceWindow {
    pub open: bool,
    log_stdout: bool,
}

impl Default for TraceWindow {
    fn default() -> Self {
        Self {
            open: true,
            log_stdout: false,
        }
    }
}

impl Window for TraceWindow {
    fn show(
        &mut self,
        ctx: &egui::Context,
        _boy: &QBoy,
        debug: &DebugState,
    ) -> Option<QBoyAppAction> {
        if !self.open {
            return None;
        }

        let mut action: Option<QBoyAppAction> = None;

        let p_log_stdout = self.log_stdout;

        egui::Window::new("📜 Trace")
            .open(&mut self.open)
            .min_width(620.0)
            .min_height(300.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("🗑️ Clear").clicked() {
                        action = Some(QBoyAppAction::ClearTrace);
                    }
                    ui.checkbox(&mut self.log_stdout, "Log to stdout");
                    if p_log_stdout != self.log_stdout {
                        action = Some(QBoyAppAction::ToggleLogStdout);
                    }
                });
                ui.separator();

                let height = ui.available_height();

                TableBuilder::new(ui)
                    .striped(true)
                    .max_scroll_height(height)
                    .id_salt("trace_table")
                    .column(Column::exact(100.0)) // opcode
                    .column(Column::exact(120.0)) // post opcode
                    .column(Column::remainder()) // regs
                    .header(20.0, |mut header| {
                        header.col(|ui| {
                            ui.strong("OPCODE");
                        });
                        header.col(|ui| {
                            ui.strong("POST OPCODE");
                        });
                        header.col(|ui| {
                            ui.strong("REGS");
                        });
                    })
                    .body(|body| {
                        let row_height = 18.0;
                        let num_rows = debug.trace_buff.len();

                        body.rows(row_height, num_rows, |mut row| {
                            let row_index = row.index();
                            if let Some(t) = debug.trace_buff.get(row_index) {
                                row.col(|ui| {
                                    ui.label(format!("{:02X}", t.opcode));
                                });
                                row.col(|ui| {
                                    ui.label(format!(
                                        "{:02X}:{:02X}:{:02X}:{:02X}",
                                        t.post_opcode[0],
                                        t.post_opcode[1],
                                        t.post_opcode[2],
                                        t.post_opcode[3]
                                    ));
                                });
                                row.col(|ui| {
                                    ui.label(t.regs.log_state_nomem());
                                });
                            }
                        });
                    });
            });

        return action;
    }
}
