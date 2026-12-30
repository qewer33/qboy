use alloc::vec::Vec;

use crate::mem::Mem;

#[derive(Default)]
pub struct Serial {
    pub out: Vec<u8>,
    sb: u8,
    sc: u8,
    interrupt: bool,
}

impl Mem for Serial {
    fn read(&self, addr: u16) -> u8 {
        match addr {
            // sb
            0xFF01 => self.sb,
            // sc
            0xFF02 => self.sc | 0x7E,
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            // sb
            0xFF01 => self.sb = val,
            // sc
            0xFF02 => {
                if (val & 0x81) == 0x81 {
                    // push sb to out buffer
                    self.out.push(self.sb);
                    // clear bit 7 to indicate transfer completion
                    self.sc = val & 0x7F;
                    // update sb
                    self.sb = 0xFF;
                    // raise interrupt
                    self.interrupt = true;
                } else {
                    self.sc = val & 0x81;
                }
            }
            _ => {}
        }
    }
}
