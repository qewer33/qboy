use crate::{mem::Mem, qboy::QBoyJoypadButton};

#[derive(Default)]
pub struct Joypad {
    pub btns_selected: bool,
    pub dpad_selected: bool,
    // button pressed bools
    pub dpad_up: bool,
    pub dpad_down: bool,
    pub dpad_right: bool,
    pub dpad_left: bool,
    pub btn_a: bool,
    pub btn_b: bool,
    pub btn_start: bool,
    pub btn_select: bool,
}

impl Joypad {
    pub fn press(&mut self, button: QBoyJoypadButton) {
        match button {
            QBoyJoypadButton::DpadUp => self.dpad_up = true,
            QBoyJoypadButton::DpadDown => self.dpad_down = true,
            QBoyJoypadButton::DpadRight => self.dpad_right = true,
            QBoyJoypadButton::DpadLeft => self.dpad_left = true,
            QBoyJoypadButton::A => self.btn_a = true,
            QBoyJoypadButton::B => self.btn_b = true,
            QBoyJoypadButton::Start => self.btn_start = true,
            QBoyJoypadButton::Select => self.btn_select = true,
        };
    }

    pub fn release(&mut self, button: QBoyJoypadButton) {
        match button {
            QBoyJoypadButton::DpadUp => self.dpad_up = false,
            QBoyJoypadButton::DpadDown => self.dpad_down = false,
            QBoyJoypadButton::DpadRight => self.dpad_right = false,
            QBoyJoypadButton::DpadLeft => self.dpad_left = false,
            QBoyJoypadButton::A => self.btn_a = false,
            QBoyJoypadButton::B => self.btn_b = false,
            QBoyJoypadButton::Start => self.btn_start = false,
            QBoyJoypadButton::Select => self.btn_select = false,
        };
    }
}

impl Mem for Joypad {
    fn read(&self, _addr: u16) -> u8 {
        let mut joyp = 0xFF;

        if self.btns_selected {
            joyp &= !(1 << 5); // set btn enable bit
            if self.btn_start {
                joyp &= !(1 << 3);
            }
            if self.btn_select {
                joyp &= !(1 << 2);
            }
            if self.btn_b {
                joyp &= !(1 << 1);
            }
            if self.btn_a {
                joyp &= !(1 << 0);
            }
        }
        if self.dpad_selected {
            joyp &= !(1 << 4); // set dpad enable bit
            if self.dpad_down {
                joyp &= !(1 << 3);
            }
            if self.dpad_up {
                joyp &= !(1 << 2);
            }
            if self.dpad_left {
                joyp &= !(1 << 1);
            }
            if self.dpad_right {
                joyp &= !(1 << 0);
            }
        }

        joyp
    }

    fn write(&mut self, _addr: u16, val: u8) {
        self.btns_selected = (val >> 5) & 1 == 0;
        self.dpad_selected = (val >> 4) & 1 == 0;
    }
}
