use std::fmt::Display;

use crate::{bus::Bus, cpu::Cpu, ppu::Ppu};

pub type QBoyResult<T> = Result<T, QBoyErr>;

pub enum QBoyErr {
    UnimplementedOpcode(u8),
    UnimplementedPrefixOpcode(u8),
    UnsupportedMBCType(u8),
    UnknownCartridgeRAMSize(u8),
}

#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum QBoyJoypadButton {
    DpadUp,
    DpadDown,
    DpadRight,
    DpadLeft,
    A,
    B,
    Start,
    Select,
}

impl Display for QBoyErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            QBoyErr::UnimplementedOpcode(opcode) => {
                write!(f, "Unimplemented Opcode: 0x{:02X}", opcode)
            }
            QBoyErr::UnimplementedPrefixOpcode(opcode) => {
                write!(f, "Unimplemented 0xCB Prefix Opcode: 0x{:02X}", opcode)
            }
            QBoyErr::UnsupportedMBCType(mbc) => {
                write!(f, "Unsupported MBC Type: 0x{:02X}", mbc)
            }
            QBoyErr::UnknownCartridgeRAMSize(size) => {
                write!(f, "Unknown Cartridge RAM Size: 0x{:02X}", size)
            }
        }
    }
}

pub struct QBoy {
    pub cpu: Cpu,
    pub bus: Bus,
}

impl Default for QBoy {
    fn default() -> Self {
        Self {
            cpu: Cpu::new(),
            bus: Bus::default(),
        }
    }
}

impl QBoy {
    pub fn new() -> Self {
        QBoy::default()
    }

    pub fn step_cpu(&mut self) -> QBoyResult<u8> {
        // step CPU
        let mcycles = self.cpu.step(&mut self.bus)?;

        Ok(mcycles)
    }

    pub fn reset(&mut self) {
        self.cpu.reset();
        self.bus.ppu = Ppu::default();
    }

    pub fn serial_out(&self) -> Vec<u8> {
        self.bus.serial.out.clone()
    }

    pub fn serial_flush(&mut self) {
        self.bus.serial.out = vec![];
    }

    pub fn press_joypad_button(&mut self, button: QBoyJoypadButton) {
        self.bus.joypad.press(button);
    }

    pub fn release_joypad_button(&mut self, button: QBoyJoypadButton) {
        self.bus.joypad.release(button);
    }
}
