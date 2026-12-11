use qboy_core::QBoy;

use crate::{app::QBoyAppAction, debug::DebugState, view::ViewState};

pub mod lcd;
pub mod toolbar;

pub trait Widget {
    fn show(&mut self, ui: &mut egui::Ui, boy: &QBoy, debug: &DebugState, view: &ViewState) -> Option<QBoyAppAction>;
}
