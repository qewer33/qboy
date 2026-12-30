use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use crate::{
    mem::Mem,
    qboy::{QBoyErr, QBoyResult},
};

#[derive(Debug, Default)]
pub enum MBCType {
    #[default]
    ROMOnly,
    // ref: https://gbdev.io/pandocs/MBC1.html
    MBC1 {
        ram_enabled: bool,
        bank1: u8,
        bank2: u8,
        mode: bool,
    },
    MBC2,
}

#[derive(Debug, Default)]
pub struct MBC {
    pub mbc_type: MBCType,
    pub ram: bool,
    pub battery: bool,
    pub timer: bool,
    pub rumble: bool,
    rom_low: usize,
    rom_high: usize,
}

impl MBC {
    // builder functions
    fn new(mbc_type: MBCType) -> Self {
        Self {
            mbc_type,
            ..Self::default()
        }
    }

    fn mbc1() -> Self {
        Self {
            mbc_type: MBCType::MBC1 {
                ram_enabled: false,
                bank1: 1,
                bank2: 0,
                mode: false,
            },
            ..Self::default()
        }
    }

    fn ram(mut self) -> Self {
        self.ram = true;
        self
    }

    fn battery(mut self) -> Self {
        self.battery = true;
        self
    }

    fn timer(mut self) -> Self {
        self.timer = true;
        self
    }

    fn rumble(mut self) -> Self {
        self.rumble = true;
        self
    }

    // ref: https://gbdev.io/pandocs/The_Cartridge_Header.html#0147--cartridge-type
    fn from_byte(byte: u8) -> QBoyResult<Self> {
        match byte {
            0x00 => Ok(Self::new(MBCType::ROMOnly)),
            0x01 => Ok(Self::mbc1()),
            0x02 => Ok(Self::mbc1().ram()),
            0x03 => Ok(Self::mbc1().ram().battery()),
            0x05 => Ok(Self::new(MBCType::MBC2)),
            _ => Err(QBoyErr::UnsupportedMBCType(byte)),
        }
    }

    /// handles writes on MBC control registers
    fn write_control(&mut self, addr: u16, val: u8) {
        match &mut self.mbc_type {
            MBCType::ROMOnly => {}
            MBCType::MBC1 {
                ram_enabled,
                bank1,
                bank2,
                mode,
            } => match addr {
                // ram enable
                0x0000..=0x1FFF => {
                    *ram_enabled = (val & 0x0F) == 0xA;
                }
                // bank1
                0x2000..=0x3FFF => {
                    let mut res = val & 0x1F;
                    if res == 0 {
                        res = 1;
                    }
                    *bank1 = res;
                }
                // bank2
                0x4000..=0x5FFF => {
                    *bank2 = val & 0x03;
                }
                // mode
                0x6000..=0x7FFF => {
                    *mode = (val & 0x01) == 1;
                }
                _ => unreachable!(),
            },
            MBCType::MBC2 => {}
        }
    }

    /// handle translation of ROM reads according to the MBC, returns ROM index
    fn translate_rom(&self, addr: u16, rom_len: usize) -> usize {
        let bank_cnt_mask = (rom_len / 16384) - 1; // divide by 16 KiB
        const BANK_OFFSET: usize = 0x4000; // 16 KiB

        return match self.mbc_type {
            MBCType::ROMOnly => addr as usize,
            MBCType::MBC1 {
                bank1, bank2, mode, ..
            } => match addr {
                0x0000..=0x3FFF => {
                    if !mode {
                        // mode 0 is bank 0
                        addr as usize
                    } else {
                        // mode 1
                        let bank = (bank2 << 5) as usize & bank_cnt_mask;
                        bank * BANK_OFFSET + addr as usize
                    }
                }
                0x4000..=0x7FFF => {
                    let bank = ((bank2 << 5) | bank1) as usize & bank_cnt_mask;
                    bank * BANK_OFFSET + (addr as usize - BANK_OFFSET)
                }
                _ => unreachable!(),
            },
            MBCType::MBC2 => addr as usize, // temp
        };
    }

    fn update_rom_low_high(&mut self, rom_len: usize) {
        self.rom_low = self.translate_rom(0x0000, rom_len);
        self.rom_high = self.translate_rom(0x4000, rom_len);
    }

    /// handle translation of exRAM reads according to the MBC, returns optional exRAM index
    fn translate_exram(&self, addr: u16, ram_len: usize) -> Option<usize> {
        if ram_len == 0 {
            return None;
        }

        const BANK_OFFSET: usize = 0x2000;

        return match self.mbc_type {
            MBCType::ROMOnly => None,
            MBCType::MBC1 {
                ram_enabled,
                bank2,
                mode,
                ..
            } => {
                if !ram_enabled {
                    None
                } else {
                    match addr {
                        0xA000..=0xBFFF => {
                            // mode 0 is bank 0, mode 1 is bank2
                            let bank = if mode { bank2 as usize } else { 0 };
                            Some((bank * BANK_OFFSET + (addr - 0xA000) as usize) % ram_len)
                        }
                        _ => unreachable!(),
                    }
                }
            }
            MBCType::MBC2 => None, // temp
        };
    }
}

pub struct Cartridge {
    pub title: String,
    pub mbc: MBC,
    rom: Vec<u8>,
    exram: Vec<u8>,
}

impl Default for Cartridge {
    fn default() -> Self {
        Cartridge::empty()
    }
}

impl Mem for Cartridge {
    #[inline]
    fn read(&self, addr: u16) -> u8 {
        match addr {
            // read from ROM
            0x0000..=0x7FFF => {
                if addr < 0x4000 {
                    self.rom[self.mbc.rom_low + addr as usize]
                } else {
                    self.rom[self.mbc.rom_high + (addr as usize - 0x4000)]
                }
            }
            // read from exRAM
            0xA000..=0xBFFF => {
                if let Some(index) = self.mbc.translate_exram(addr, self.exram.len()) {
                    self.exram[index]
                } else {
                    0xFF
                }
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            // write to MBC
            0x0000..=0x7FFF => {
                self.mbc.write_control(addr, val);
                self.mbc.update_rom_low_high(self.rom.len());
            }
            // write to exRAM
            0xA000..=0xBFFF => {
                if let Some(index) = self.mbc.translate_exram(addr, self.exram.len()) {
                    self.exram[index] = val;
                }
            }
            _ => {}
        };
    }
}

impl Cartridge {
    pub fn from_bytes(bytes: Vec<u8>) -> QBoyResult<Self> {
        // read title
        let mut title = "".to_string();
        for &b in &bytes[0x0134..=0x0143] {
            if b == 0x00 {
                break;
            }
            title.push(b as char);
        }

        // read MBC type
        let mut mbc = MBC::from_byte(bytes[0x0147])?;
        mbc.update_rom_low_high(bytes.len());

        // read exram size
        let exram_size = if mbc.ram {
            // ref: https://gbdev.io/pandocs/The_Cartridge_Header.html#0149--ram-size
            match bytes[0x0149] {
                0x00 => 0,
                0x02 => 8192,   // 8 KiB
                0x03 => 32768,  // 32 Kib
                0x04 => 131072, // 128 KiB
                0x05 => 65536,  // 64 KiB
                size => {
                    return Err(QBoyErr::UnknownCartridgeRAMSize(size));
                }
            }
        } else {
            0
        };

        Ok(Self {
            title,
            mbc,
            rom: bytes,
            exram: vec![0; exram_size],
        })
    }

    pub fn empty() -> Self {
        Self {
            title: "".to_string(),
            mbc: MBC::default(),
            rom: vec![0; 0x8000],
            exram: vec![0; 0x2000],
        }
    }
}
