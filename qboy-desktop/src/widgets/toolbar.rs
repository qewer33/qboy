use crate::{
    app::QBoyAppAction,
    config::{QBoyAppConfig, view::ViewScale},
    debug::DebugState,
    widgets::Widget,
};

#[derive(Default)]
pub struct Toolbar {
    pub debug_mode: bool,
    pub selected_scale: usize,
}

impl Widget for Toolbar {
    fn show(
        &mut self,
        ui: &mut egui::Ui,
        _boy: &qboy_core::QBoy,
        debug: &DebugState,
        config: &mut QBoyAppConfig,
    ) -> Option<crate::app::QBoyAppAction> {
        let mut action: Option<QBoyAppAction> = None;

        ui.columns_const(|[left, center, right]| {
            left.horizontal(|ui| {
                ui.label("QBoy Emulator");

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
            });

            let id = center.scope_id().with("center_group_width");
            let last_width = center.data(|d| d.get_temp::<f32>(id)).unwrap_or(0.0);
            let pad = ((center.available_width() - last_width) / 2.0).max(0.0);
            center.horizontal(|ui| {
                ui.add_space(pad);

                let width = ui
                    .horizontal(|ui| {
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
                    })
                    .response
                    .rect
                    .width();

                ui.data_mut(|d| d.insert_temp(id, width));
            });

            right.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.checkbox(&mut self.debug_mode, "Debug");

                ui.separator();

                ui.checkbox(&mut config.view.pixel_grid, "Grid");

                let selected_theme = config.view.shade_themes[config.view.selected_theme].clone();
                let selected_text = Self::theme_label(&selected_theme);
                egui::ComboBox::from_id_salt("theme_combo")
                    .selected_text(selected_text)
                    .show_ui(ui, |ui| {
                        for (i, theme) in config.view.shade_themes.iter().enumerate() {
                            ui.selectable_value(
                                &mut config.view.selected_theme,
                                i,
                                Self::theme_label(theme),
                            );
                        }
                    });
                ui.label("Colors");

                let scale_list = ViewScale::string_list();
                egui::ComboBox::from_id_salt("scale_combo").show_index(
                    ui,
                    &mut self.selected_scale,
                    scale_list.len(),
                    |i| scale_list[i].clone(),
                );
                config.view.scale = ViewScale::from_string(scale_list[self.selected_scale].clone());
                ui.label("Scale");
            });
        });

        action
    }
}

impl Toolbar {
    /// theme label build helper
    fn theme_label(theme: &(String, [egui::Color32; 4])) -> egui::text::LayoutJob {
        let mut job = egui::text::LayoutJob::default();
        for c in theme.1 {
            job.append(
                "■",
                0.0,
                egui::TextFormat::simple(egui::FontId::default(), c),
            );
        }
        job.append(theme.0.as_str(), 6.0, egui::TextFormat::default());
        job
    }
}
