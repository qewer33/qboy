use eframe::egui;
use qboy_core::QBoy;

pub struct CpuWindow {
    open: bool,
}

impl Default for CpuWindow {
    fn default() -> Self {
        Self { open: true }
    }
}

impl CpuWindow {
    pub fn show(&mut self, ctx: &egui::Context, boy: &QBoy) {
        if !self.open {
            return;
        }

        egui::Window::new("CPU")
            .open(&mut self.open)
            .auto_sized()
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("Run").clicked() {}
                    if ui.button("Step").clicked() {}
                });

                egui::Grid::new("cpu_properties")
                    .num_columns(2)
                    .spacing([40.0, 10.0])
                    .striped(true)
                    .show(ui, |ui| {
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
                            if boy.cpu.regs.f_sub() { "S" } else { "-" },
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

                        ui.label("SP");
                        ui.label(format!("0x{:04X}", boy.cpu.regs.sp));
                        ui.end_row();

                        ui.label("PC");
                        ui.label(format!("0x{:04X}", boy.cpu.regs.pc));
                        ui.end_row();
                    });
            });
    }
}
