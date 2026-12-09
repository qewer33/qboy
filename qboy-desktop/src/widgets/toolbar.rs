use crate::{app::QBoyAppAction, debug::DebugState, widgets::Widget};

#[derive(Default)]
pub struct Toolbar {
    pub debug_mode: bool,
}

impl Widget for Toolbar {
    fn show(
        &mut self,
        ui: &mut egui::Ui,
        _boy: &qboy_core::QBoy,
        debug: &DebugState,
    ) -> Option<crate::app::QBoyAppAction> {
        let mut action: Option<QBoyAppAction> = None;

        ui.horizontal(|ui| {
            ui.label("QBoy Emulator");
            ui.separator();
            if ui
                .add_enabled(!debug.running, egui::Button::new("▶ Run"))
                .clicked()
            {
                action = Some(QBoyAppAction::RunBoy);
            }
            if ui
                .add_enabled(debug.running, egui::Button::new("⏹ Stop"))
                .clicked()
            {
                action = Some(QBoyAppAction::StopBoy);
            }
            if ui
                .add_enabled(!debug.running, egui::Button::new("🔄 Reset"))
                .clicked()
            {
                action = Some(QBoyAppAction::ResetBoy);
            }
            ui.separator();
            if ui
                .add_enabled(!debug.running, egui::Button::new("➜] Load ROM"))
                .clicked()
            {
                let path = rfd::FileDialog::new().pick_file();
                if let Some(path) = path {
                    action = Some(QBoyAppAction::LoadCartridge(path));
                }
            }
            ui.separator();
            ui.checkbox(&mut self.debug_mode, "Debug mode");
        });

        action
    }
}
