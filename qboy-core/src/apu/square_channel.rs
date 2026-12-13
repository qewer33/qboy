#[derive(Default)]
pub struct SquareChannel {
    // registers
    pub audsweep: u8,
    pub audlen: u8,
    pub audenv: u8,
    pub audlow: u8,
    pub audhigh: u8,
    // state
    pub enabled: bool,
    timer: u16,
    step: u8,
    volume: u8,
    pub len: u8,
    env_timer: u8,
    env_pace: u8,
    env_dir: bool,
    // ch1 freq sweep
    sweep_timer: u8,
    shadow_period: u16,
}

impl SquareChannel {
    pub(super) fn step_once(&mut self) -> u8 {
        // decrement timer
        self.timer = self.timer.wrapping_sub(1);
        // reload timer when it hits 0
        if self.timer == 0 {
            self.reload_timer();
            // increment step and wrap it at 8
            self.step = self.step.wrapping_add(1);
            if self.step >= 8 {
                self.step = 0;
            }
        }

        // set step based on duty cycle
        let mut step = false;

        let duty = match (self.audlen >> 6) & 0x03 {
            0b00 => 0,
            0b01 => 1,
            0b10 => 3,
            0b11 => 5,
            _ => unreachable!(),
        };
        if self.step <= duty {
            step = true;
        }

        // output channel volume
        if step && self.enabled { self.volume } else { 0 }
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

    pub(super) fn step_sweep(&mut self) {
        // return if pace 0
        if self.sweep_pace() == 0 {
            return;
        }

        self.sweep_timer = self.sweep_timer.wrapping_sub(1);
        if self.sweep_timer == 0 {
            self.sweep_timer = self.sweep_pace();

            // calculate new period
            let step = (self.audsweep & 0x07);
            let change = self.shadow_period >> step;
            let new_period = if (self.audsweep >> 3) & 1 == 1 {
                self.shadow_period - change
            } else {
                self.shadow_period + change
            };

            if new_period >= 2048 {
                self.enabled = false;
            } else if step != 0 {
                self.shadow_period = new_period;
                self.set_period(new_period);
            }
        }
    }

    pub(super) fn trigger(&mut self) {
        self.enabled = true;

        // set volume to envelope starting volume
        self.volume = self.audenv >> 4;
        // set envelope dir and pace
        self.env_dir = (self.audenv >> 3) & 1 == 1;
        self.env_pace = self.audenv & 0x07;
        self.env_timer = self.env_pace;

        // set sweep timer and shadow period
        self.sweep_timer = self.sweep_pace();
        self.shadow_period = self.get_period();

        self.reload_timer();

        // set len if zero
        if self.len == 0 {
            self.len = 64;
        }
    }

    pub(super) fn dac_enabled(&self) -> bool {
        (self.audenv >> 3) != 0
    }

    fn len_enabled(&self) -> bool {
        (self.audhigh >> 6) & 1 != 0
    }

    fn sweep_pace(&self) -> u8 {
        (self.audsweep >> 4) & 0x07
    }

    fn reload_timer(&mut self) {
        let period = self.get_period();
        self.timer = (2048 - period) * 4;
    }

    fn get_period(&self) -> u16 {
        ((self.audhigh & 0x07) as u16) << 8 | self.audlow as u16
    }

    fn set_period(&mut self, val: u16) {
        self.audlow = val as u8;
        self.audhigh = self.audhigh & 0xF8 | ((val >> 8) & 0x07) as u8;
    }
}
