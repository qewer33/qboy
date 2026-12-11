use eframe::egui;
use qboy_core::QBoy;

use crate::{app::QBoyAppAction, debug::DebugState, windows::Window};

pub struct PpuWindow {
    pub open: bool,
}

impl Default for PpuWindow {
    fn default() -> Self {
        Self { open: true }
    }
}

impl Window for PpuWindow {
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

        egui::Window::new("🖥️ PPU")
            .open(&mut self.open)
            .auto_sized()
            .show(ctx, |ui| {
                egui::Grid::new("ppu_properties")
                    .num_columns(2)
                    .spacing([30.0, 10.0])
                    .striped(true)
                    .min_col_width(115.0)
                    .show(ui, |ui| {
                        ui.label("frame ready");
                        ui.label(boy.bus.ppu.frame_ready.to_string());
                        ui.end_row();

                        ui.label("lcd on");
                        ui.label(boy.bus.ppu.lcd_on.to_string());
                        ui.end_row();

                        ui.label("mode");
                        ui.label(format!("{:#?}", boy.bus.ppu.mode));
                        ui.end_row();

                        ui.label("STAT");
                        ui.label(format!("0x{:02X}", boy.bus.ppu.stat));
                        ui.end_row();

                        ui.label("LCDC");
                        ui.label(format!("0x{:02X}", boy.bus.ppu.lcdc));
                        ui.end_row();

                        ui.label("SCY");
                        ui.label(format!("0x{:02X}", boy.bus.ppu.scy));
                        ui.end_row();

                        ui.label("SCX");
                        ui.label(format!("0x{:02X}", boy.bus.ppu.scx));
                        ui.end_row();

                        ui.label("LY");
                        ui.label(format!("0x{:02X}", boy.bus.ppu.ly));
                        ui.end_row();

                        ui.label("LYC");
                        ui.label(format!("0x{:02X}", boy.bus.ppu.lyc));
                        ui.end_row();

                        ui.label("BDP");
                        ui.label(format!("0x{:02X}", boy.bus.ppu.bgp));
                        ui.end_row();

                        ui.label("OBP0");
                        ui.label(format!("0x{:02X}", boy.bus.ppu.obp0));
                        ui.end_row();

                        ui.label("OBP1");
                        ui.label(format!("0x{:02X}", boy.bus.ppu.obp1));
                        ui.end_row();

                        ui.label("WY");
                        ui.label(format!("0x{:02X}", boy.bus.ppu.wy));
                        ui.end_row();

                        ui.label("WX");
                        ui.label(format!("0x{:02X}", boy.bus.ppu.wx));
                        ui.end_row();
                    });
            });

        return action;
    }
}
