use qboy_core::QBoy;

use crate::{app::QBoyAppAction, debug::DebugState};

pub mod lcd;
pub mod toolbar;

pub trait Widget {
    fn show(&mut self, ui: &mut egui::Ui, boy: &QBoy, debug: &DebugState) -> Option<QBoyAppAction>;
}
