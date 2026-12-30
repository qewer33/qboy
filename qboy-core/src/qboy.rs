use alloc::fmt::Display;
use alloc::vec::Vec;

use crate::{bus::Bus, cartridge::Cartridge, cpu::Cpu};

pub const LCD_WIDTH: usize = 160;
pub const LCD_HEIGHT: usize = 144;
pub const LCD_PIXELS: usize = LCD_WIDTH * LCD_HEIGHT;
pub const LCD_FRAMERATE: f64 = 59.7275;
pub const LCD_FRAMETIME: f64 = 1000.0 / LCD_FRAMERATE; // ~16.74ms ms per frame

pub type QBoyResult<T> = Result<T, QBoyErr>;
pub type QBoyFrameBuf = [u8; LCD_PIXELS];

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
    fn fmt(&self, f: &mut alloc::fmt::Formatter<'_>) -> alloc::fmt::Result {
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

    pub fn step_frame(&mut self) -> QBoyResult<&QBoyFrameBuf> {
        let mut mcycles: u32 = 0;
        while !self.bus.ppu.frame_ready && mcycles < 17_556 {
            mcycles += self.cpu.step(&mut self.bus)? as u32;
        }

        self.bus.ppu.frame_ready = false;

        Ok(&self.bus.ppu.framebuf)
    }

    pub fn step_cpu(&mut self) -> QBoyResult<u8> {
        // step CPU
        let mcycles = self.cpu.step(&mut self.bus)?;

        Ok(mcycles)
    }

    pub fn load_rom(&mut self, bytes: Vec<u8>) -> QBoyResult<()> {
        let cartridge = Cartridge::from_bytes(bytes)?;
        self.bus.cartridge = cartridge;
        Ok(())
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn audio_samples(&mut self) -> Vec<f32> {
        core::mem::take(&mut self.bus.apu.samples)
    }

    pub fn serial_out(&self) -> Vec<u8> {
        self.bus.serial.out.clone()
    }

    pub fn serial_flush(&mut self) {
        self.bus.serial.out = Vec::new();
    }

    pub fn press_joypad_button(&mut self, button: QBoyJoypadButton) {
        self.bus.joypad.press(button);
    }

    pub fn release_joypad_button(&mut self, button: QBoyJoypadButton) {
        self.bus.joypad.release(button);
    }

    pub fn disable_apu_emulation(&mut self) {
        self.bus.apu.disable_emulate = true;
    }
}
