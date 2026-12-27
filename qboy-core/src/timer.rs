use crate::{bus::Interrupt, mem::Mem};

/// the hardware timer
///
/// ref: https://gbdev.io/pandocs/Timer_and_Divider_Registers.html
#[derive(Default)]
pub struct Timer {
    pub irq: Option<Interrupt>, // interrupt flag
    pub tima: u8,
    pub tma: u8,
    pub tac: u8,
    cnt: u16,    // internal 16-bit counter
    p_bit: bool, // bit tracker for falling edge detection
}

impl Timer {
    // inline early return
    #[inline]
    pub fn step(&mut self, tcycles: u16) {
        // if enable bit off
        if !self.tac_en() {
            // increment internal counter
            self.cnt = self.cnt.wrapping_add(tcycles);
            return;
        }

        self.step_events(tcycles);
    }

    // the actual step function not inlined
    #[inline(never)]
    fn step_events(&mut self, tcycles: u16) {
        for _ in 0..(tcycles / 4) {
            // increment internal counter
            self.cnt = self.cnt.wrapping_add(4);
            // handle falling edge
            self.update_edge();
        }
    }

    fn update_edge(&mut self) {
        // get bit pos and current bit
        let bit_pos = match self.tac & 0x03 {
            0 => 9, // 1024
            1 => 3, // 16
            2 => 5, // 64
            3 => 7, // 256
            _ => unreachable!(),
        };
        // timer enabled and counter bit 1
        let c_bit = (self.tac & 0x04 != 0) && ((self.cnt >> bit_pos) & 1 != 0);

        // update tima on edge
        if self.p_bit && !c_bit {
            let (ntima, ovf) = self.tima.overflowing_add(1);
            // reload tma if overflow
            if ovf {
                self.tima = self.tma;
                self.irq = Some(Interrupt::Timer); // raise interrupt
            } else {
                self.tima = ntima;
            }
        }

        self.p_bit = c_bit;
    }

    pub fn cycles_until_event(&self) -> u16 {
        if !self.tac_en() {
            456
        } else {
            let period = match self.tac & 0x03 {
                0 => 1024,
                1 => 16,
                2 => 64,
                3 => 256,
                _ => unreachable!(),
            };
            period - (self.cnt % period) - 4
        }
    }

    fn tac_en(&self) -> bool {
        (self.tac >> 2) & 1 != 0
    }
}

impl Mem for Timer {
    fn read(&self, addr: u16) -> u8 {
        match addr {
            0xFF04 => (self.cnt >> 8) as u8,
            0xFF05 => self.tima,
            0xFF06 => self.tma,
            0xFF07 => self.tac | 0xF8,
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0xFF04 => {
                self.cnt = 0;
                self.update_edge();
            }
            0xFF05 => self.tima = val,
            0xFF06 => self.tma = val,
            0xFF07 => {
                self.tac = val & 0x07;
                self.update_edge();
            }
            _ => {}
        }
    }
}
