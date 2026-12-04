use qboy_core::QBoy;

use crate::{
    app::QBoyAppAction,
    debug::DebugState,
    windows::{
        cartridge::CartridgeWindow, cpu::CpuWindow, logs::LogsWindow, memview::MemViewWindow,
        serial::SerialWindow, testroms::TestRomsWindow, trace::TraceWindow,
    },
};

pub mod cartridge;
pub mod cpu;
pub mod logs;
pub mod memview;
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
