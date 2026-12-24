#[derive(Default)]
pub struct WaveChannel {
    // registers
    pub audena: u8,
    pub audlen: u8,
    pub audlevel: u8,
    pub audlow: u8,
    pub audhigh: u8,
    pub waveram: [u8; 16],
    // state
    pub enabled: bool,
    timer: u16,
    step: u8,
    pub len: u16,
}

impl WaveChannel {
    pub(super) fn step_once(&mut self) -> u8 {
        // decrement timer
        self.timer = self.timer.wrapping_sub(1);
        // reload timer when it hits 0
        if self.timer == 0 {
            self.reload_timer();
            // increment step and wrap it at 32
            self.step = self.step.wrapping_add(1);
            if self.step >= 32 {
                self.step = 0;
            }
        }

        // high nibble if even, low if odd
        let pos = (self.step / 2) as usize;
        let sample = if self.step % 2 == 0 {
            self.waveram[pos] >> 4
        } else {
            self.waveram[pos] & 0x0F
        };

        let out_level = (self.audlevel >> 5) & 0x03;
        if !self.enabled || out_level == 0 {
            0
        } else {
            // shift by out level
            sample >> (out_level - 1)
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

    pub(super) fn trigger(&mut self) {
        if self.dac_enabled() {
            self.enabled = true;
        }

        self.reload_timer();
        self.step = 0;

        // set len if zero
        if self.len == 0 {
            self.len = 256;
        }
    }

    pub(super) fn dac_enabled(&self) -> bool {
        (self.audena >> 7) != 0
    }

    fn len_enabled(&self) -> bool {
        (self.audhigh >> 6) & 1 != 0
    }

    fn reload_timer(&mut self) {
        let period = self.get_period();
        self.timer = (2048 - period) * 2;
    }

    fn get_period(&self) -> u16 {
        ((self.audhigh & 0x07) as u16) << 8 | self.audlow as u16
    }
}
