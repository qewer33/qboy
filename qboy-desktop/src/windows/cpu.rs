use eframe::egui;
use qboy_core::QBoy;

use crate::{app::QBoyAppAction, debug::DebugState, windows::Window};

pub struct CpuWindow {
    pub open: bool,
}

impl Default for CpuWindow {
    fn default() -> Self {
        Self { open: true }
    }
}

impl Window for CpuWindow {
    fn show(
        &mut self,
        ctx: &egui::Context,
        boy: &QBoy,
        debug: &DebugState,
    ) -> Option<QBoyAppAction> {
        if !self.open {
            return None;
        }

        let mut action: Option<QBoyAppAction> = None;

        egui::Window::new("🖥️ CPU")
            .open(&mut self.open)
            .auto_sized()
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(!debug.running, egui::Button::new("▶ Run"))
                        .clicked()
                    {
                        action = Some(QBoyAppAction::RunBoy);
                    }
                    if ui
                        .add_enabled(debug.running, egui::Button::new("⏹ Stop"))
                        .clicked()
                    {
                        action = Some(QBoyAppAction::StopBoy);
                    }
                    if ui
                        .add_enabled(!debug.running, egui::Button::new("⏩︎ Step"))
                        .clicked()
                    {
                        action = Some(QBoyAppAction::StepBoy);
                    }
                    if ui
                        .add_enabled(!debug.running, egui::Button::new("🔄 Reset"))
                        .clicked()
                    {
                        action = Some(QBoyAppAction::ResetBoy);
                    }
                });

                egui::Grid::new("cpu_properties")
                    .num_columns(2)
                    .spacing([30.0, 10.0])
                    .striped(true)
                    .min_col_width(115.0)
                    .show(ui, |ui| {
                        ui.label("running");
                        ui.label(debug.running.to_string());
                        ui.end_row();

                        ui.label("halted");
                        ui.label(boy.cpu.halted.to_string());
                        ui.end_row();

                        ui.label("ime");
                        ui.label(boy.cpu.ime.to_string());
                        ui.end_row();

                        ui.label("A");
                        ui.label(format!("0x{:02X}", boy.cpu.regs.a));
                        ui.end_row();

                        ui.label("F");
                        ui.label(format!(
                            "{}{}{}{}",
                            if boy.cpu.regs.f_zero() { "Z" } else { "-" },
                            if boy.cpu.regs.f_sub() { "N" } else { "-" },
                            if boy.cpu.regs.f_hcarry() { "H" } else { "-" },
                            if boy.cpu.regs.f_carry() { "C" } else { "-" }
                        ));
                        ui.end_row();

                        ui.label("B");
                        ui.label(format!("0x{:02X}", boy.cpu.regs.b));
                        ui.end_row();

                        ui.label("C");
                        ui.label(format!("0x{:02X}", boy.cpu.regs.c));
                        ui.end_row();

                        ui.label("D");
                        ui.label(format!("0x{:02X}", boy.cpu.regs.d));
                        ui.end_row();

                        ui.label("E");
                        ui.label(format!("0x{:02X}", boy.cpu.regs.e));
                        ui.end_row();

                        ui.label("H");
                        ui.label(format!("0x{:02X}", boy.cpu.regs.h));
                        ui.end_row();

                        ui.label("L");
                        ui.label(format!("0x{:02X}", boy.cpu.regs.l));
                        ui.end_row();

                        ui.label("SP");
                        ui.label(format!("0x{:04X}", boy.cpu.regs.sp));
                        ui.end_row();

                        ui.label("PC");
                        ui.label(format!("0x{:04X}", boy.cpu.regs.pc));
                        ui.end_row();
                    });
            });

        return action;
    }
}
