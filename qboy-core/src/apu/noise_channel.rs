#[derive(Default)]
pub struct NoiseChannel {
    // registers
    pub audlen: u8,
    pub audenv: u8,
    pub audpoly: u8,
    pub audgo: u8,
    // state
    pub enabled: bool,
    timer: u32,
    volume: u8,
    pub len: u8,
    lfsr: u16,
    env_timer: u8,
    env_pace: u8,
    env_dir: bool,
}

impl NoiseChannel {
    pub(super) fn step_once(&mut self) -> u8 {
        // decrement timer
        self.timer = self.timer.wrapping_sub(1);
        // reload timer when it hits 0
        if self.timer == 0 {
            self.reload_timer();
            // clock the lfsr
            self.step_lfsr();
        }

        // output vol if lfsr bit 0 is 0
        if (self.lfsr & 1 == 0) && self.enabled {
            self.volume
        } else {
            0
        }
    }

    pub(super) fn step_len(&mut self) {
        if self.len_enabled() && self.len != 0 {
            self.len = self.len.wrapping_sub(1);
            // turn channel off if zero
            if self.len == 0 {
                self.enabled = false;
            }
        }
    }

    pub(super) fn step_env(&mut self) {
        // return if pace 0
        if self.env_pace == 0 {
            return;
        }

        self.env_timer = self.env_timer.wrapping_sub(1);
        if self.env_timer == 0 {
            self.env_timer = self.env_pace;
            // adjust volume
            if self.env_dir {
                self.volume = self.volume.saturating_add(1).min(15);
            } else {
                self.volume = self.volume.saturating_sub(1);
            }
        }
    }

    fn step_lfsr(&mut self) {
        // xor bit 0 and bit 1
        let xor = (self.lfsr & 1) ^ ((self.lfsr >> 1) & 1);
        self.lfsr = self.lfsr >> 1; // shift lfsr
        self.lfsr &= !(1 << 14); // clear bit 14
        self.lfsr |= (xor as u16) << 14; // set bit 14 to xor result
        // if width bit set
        if (self.audpoly >> 3) & 1 == 1 {
            self.lfsr &= !(1 << 6); // clear bit 6
            self.lfsr |= (xor as u16) << 6; // set bit 6 to xor result
        }
    }

    pub(super) fn trigger(&mut self) {
        if self.dac_enabled() {
            self.enabled = true;
        }

        // set volume to envelope starting volume
        self.volume = self.audenv >> 4;
        // set envelope dir and pace
        self.env_dir = (self.audenv >> 3) & 1 == 1;
        self.env_pace = self.audenv & 0x07;
        self.env_timer = self.env_pace;

        self.reload_timer();
        self.lfsr = 0x7FFF;

        // set len if zero
        if self.len == 0 {
            self.len = 64;
        }
    }

    pub(super) fn dac_enabled(&self) -> bool {
        (self.audenv >> 3) != 0
    }

    fn len_enabled(&self) -> bool {
        (self.audgo >> 6) & 1 != 0
    }

    fn reload_timer(&mut self) {
        const DIV_TABLE: [u32; 8] = [8, 16, 32, 48, 64, 80, 96, 112];
        let div = DIV_TABLE[(self.audpoly & 0x07) as usize];
        let shift = (self.audpoly >> 4) & 0x0F;
        self.timer = div * (2 as u32).pow(shift as u32);
    }
}
