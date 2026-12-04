use crate::mem::Mem;

#[derive(Debug)]
pub enum MBCType {
    RomOnly,
    MBC1,
    MBC2,
    MBC3,
}

impl MBCType {
    // ref: https://gbdev.io/pandocs/The_Cartridge_Header.html#0147--cartridge-type
    fn from_byte(byte: u8) -> Self {
        match byte {
            0x00 => Self::RomOnly,
            0x01 => Self::MBC1,
            0x02 => Self::MBC2,
            0x03 => Self::MBC3,
            _ => panic!("unimplemented MBC type: {byte:2X}"),
        }
    }
}

pub struct Cartridge {
    pub title: String,
    pub mbc: MBCType,
    rom: Vec<u8>,
    exram: Vec<u8>,
}

impl Default for Cartridge {
    fn default() -> Self {
        Cartridge::empty()
    }
}

impl Mem for Cartridge {
    fn read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.rom[addr as usize],
            0xA000..=0xBFFF => self.exram[addr as usize - 0xA000],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            _ => {}
        };
    }
}

impl Cartridge {
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        let mut title = "".to_string();
        for &b in &bytes[0x0134..=0x0143] {
            if b == 0x00 {
                break;
            }
            title.push(b as char);
        }

        let mbc = MBCType::from_byte(bytes[0x0147]);

        Self {
            title,
            mbc,
            rom: bytes,
            exram: vec![],
        }
    }

    pub fn empty() -> Self {
        Self {
            title: "".to_string(),
            mbc: MBCType::RomOnly,
            rom: vec![0; 0x7FFF],
            exram: vec![0; 0x1FFF],
        }
    }
}
