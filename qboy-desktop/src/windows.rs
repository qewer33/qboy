use qboy_core::QBoy;

use crate::{app::QBoyAppAction, debug::DebugState};

pub mod cartridge;
pub mod cpu;
pub mod logs;
pub mod memview;
pub mod ppu;
pub mod serial;
pub mod testroms;
pub mod trace;

pub trait Window {
    fn show(
        &mut self,
        ctx: &egui::Context,
        boy: &QBoy,
        debug: &DebugState,
    ) -> Option<QBoyAppAction>;
}
