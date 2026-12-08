use crate::widgets::Widget;

pub struct JoyPad;

impl Widget for JoyPad {
    fn show(
        &mut self,
        ctx: &mut egui::Ui,
        boy: &qboy_core::QBoy,
    ) -> Option<crate::app::QBoyAppAction> {
        None
    }
}
