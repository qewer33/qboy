use qboy_core::QBoy;

use crate::{app::QBoyAppAction, config::QBoyAppConfig, debug::DebugState};

pub mod bottombar;
pub mod lcd;
pub mod toolbar;

pub trait Widget {
    fn show(
        &mut self,
        ui: &mut egui::Ui,
        boy: &QBoy,
        debug: &DebugState,
        config: &mut QBoyAppConfig,
    ) -> Option<QBoyAppAction>;
}
