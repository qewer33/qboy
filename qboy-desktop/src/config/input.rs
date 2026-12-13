use qboy_core::qboy::QBoyJoypadButton;

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct InputConfig {
    pub keyboard_map: Vec<(egui::Key, QBoyJoypadButton)>,
    pub gamepad_map: Vec<(gilrs::Button, QBoyJoypadButton)>,
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            keyboard_map: vec![
                (egui::Key::ArrowUp, QBoyJoypadButton::DpadUp),
                (egui::Key::ArrowDown, QBoyJoypadButton::DpadDown),
                (egui::Key::ArrowRight, QBoyJoypadButton::DpadRight),
                (egui::Key::ArrowLeft, QBoyJoypadButton::DpadLeft),
                (egui::Key::Enter, QBoyJoypadButton::Start),
                (egui::Key::ShiftRight, QBoyJoypadButton::Select),
                (egui::Key::Z, QBoyJoypadButton::A),
                (egui::Key::X, QBoyJoypadButton::B),
            ],
            gamepad_map: vec![
                (gilrs::Button::DPadUp, QBoyJoypadButton::DpadUp),
                (gilrs::Button::DPadDown, QBoyJoypadButton::DpadDown),
                (gilrs::Button::DPadRight, QBoyJoypadButton::DpadRight),
                (gilrs::Button::DPadLeft, QBoyJoypadButton::DpadLeft),
                (gilrs::Button::Start, QBoyJoypadButton::Start),
                (gilrs::Button::Select, QBoyJoypadButton::Select),
                (gilrs::Button::East, QBoyJoypadButton::A),
                (gilrs::Button::South, QBoyJoypadButton::B),
            ],
        }
    }
}
