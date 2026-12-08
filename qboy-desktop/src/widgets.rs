use qboy_core::QBoy;

use crate::app::QBoyAppAction;

pub mod joypad;
pub mod lcd;

pub trait Widget {
    fn show(&mut self, ui: &mut egui::Ui, boy: &QBoy) -> Option<QBoyAppAction>;
}
