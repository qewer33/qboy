use eframe::egui;
use qboy_core::QBoy;

use crate::{app::QBoyAppAction, windows::Window};

const ROMS: [&str; 11] = [
    "01-special.gb",
    "02-interrupts.gb",
    "03-op sp,hl.gb",
    "04-op r,imm.gb",
    "05-op rp.gb",
    "06-ld r,r.gb",
    "07-jr,jp,call,ret,rst.gb",
    "08-misc instrs.gb",
    "09-op r,r.gb",
    "10-bit ops.gb",
    "11-op a,(hl).gb",
];

pub struct TestRomsWindow {
    open: bool,
    selected_rom: usize,
}

impl Default for TestRomsWindow {
    fn default() -> Self {
        Self {
            open: true,
            selected_rom: 0,
        }
    }
}

impl Window for TestRomsWindow {
    fn show(
        &mut self,
        ctx: &egui::Context,
        _boy: &QBoy,
        _debug: &crate::debug::DebugState,
    ) -> Option<QBoyAppAction> {
        if !self.open {
            return None;
        }

        let mut action: Option<QBoyAppAction> = None;

        egui::Window::new("💾 Test ROMs")
            .open(&mut self.open)
            .auto_sized()
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Select ROM");
                    egui::ComboBox::from_id_salt("test_rom_select")
                        .selected_text(ROMS[self.selected_rom])
                        .show_ui(ui, |ui| {
                            for (idx, rom_name) in ROMS.iter().enumerate() {
                                ui.selectable_value(&mut self.selected_rom, idx, *rom_name);
                            }
                        });
                    if ui.button("➜]  Load").clicked() {
                        action = Some(QBoyAppAction::LoadTestROM(
                            ROMS[self.selected_rom].to_string(),
                        ));
                    }
                });
            });

        return action;
    }
}
