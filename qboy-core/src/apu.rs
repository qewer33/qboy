use crate::mem::Mem;

pub struct Apu {
    pub audvol: u8,
    pub audterm: u8,
    pub audena: u8,
}

impl Apu {}

impl Mem for Apu {
    fn read(&self, addr: u16) -> u8 {
        0
    }

    fn write(&mut self, addr: u16, val: u8) {}
}
