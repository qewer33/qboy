use crate::mem::Mem;

#[derive(Default)]
pub struct Dma {
    pub transfer: bool,            // transfer flag for the bus
    pub transfer_src: Option<u16>, // transfer source
    pub transfer_idx: u8,          // transfer index
    tcycles: u16,                  // internal cycle tracker
}

impl Dma {
    pub fn step(&mut self, tcycles: u16) {
        for _ in 0..tcycles {
            // advance index every mcycle
            if self.tcycles >= 4 {
                self.transfer_idx += 1;
            }

            // increment internal cycle tracker
            self.tcycles += 1;
        }
    }
}

impl Mem for Dma {
    fn read(&self, _addr: u16) -> u8 {
        0xFF
    }

    fn write(&mut self, _addr: u16, val: u8) {
        self.transfer_src = Some(val as u16 * 0x100);
        self.transfer_idx = 0;
        self.transfer = true;
    }
}
