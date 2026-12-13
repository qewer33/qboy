use crate::{apu::square_channel::SquareChannel, mem::Mem};

mod square_channel;

#[derive(Default)]
pub struct Apu {
    pub samples: Vec<f32>,
    // registers
    pub audvol: u8,
    pub audterm: u8,
    pub audena: u8,
    // channels
    pub ch1: SquareChannel,
    pub ch2: SquareChannel,
    // state
    dec_cycles: u16, // audio decimation cycle counter
    seq_cycles: u16, // frame sequencer cycle counter
    seq_step: u8,    // frame sequencer step
    capacitor: f32,  // high pass filter cap
}

impl Apu {
    pub fn step(&mut self, tcycles: u16) {
        for _ in 0..tcycles {
            // increment interal cycle counters
            self.dec_cycles = self.dec_cycles.wrapping_add(1);
            self.seq_cycles = self.seq_cycles.wrapping_add(1);

            let ch1_out = self.ch1.step_once();
            let ch2_out = self.ch2.step_once();

            // frame sequencer step
            if self.seq_cycles >= 8192 {
                match self.seq_step {
                    0 => {
                        self.ch1.step_len();

                        self.ch2.step_len();
                    }
                    2 => {
                        self.ch1.step_len();
                        self.ch1.step_sweep();

                        self.ch2.step_len();
                    }
                    4 => {
                        self.ch1.step_len();

                        self.ch2.step_len();
                    }
                    6 => {
                        self.ch1.step_len();
                        self.ch1.step_sweep();

                        self.ch2.step_len();
                    }
                    7 => {
                        self.ch1.step_env();

                        self.ch2.step_env();
                    }
                    _ => {}
                }

                // increment step and wrap it at 8
                self.seq_step = self.seq_step.wrapping_add(1);
                if self.seq_step >= 8 {
                    self.seq_step = 0;
                }

                self.seq_cycles = 0; // reset cycle counter
            }

            // decimate to 48khz
            if self.dec_cycles >= 87 {
                // mix channels
                let mixed_out = (ch1_out + ch2_out) / 4;

                // high pass
                let sample = mixed_out as f32 / 15.;
                let out = sample - self.capacitor;
                self.capacitor = sample - out * 0.996;

                // push sample to buffer
                self.samples.push(out);

                self.dec_cycles = 0; // reste cycle counter
            }
        }
    }
}

impl Mem for Apu {
    fn read(&self, addr: u16) -> u8 {
        match addr {
            // ch2
            0xFF10 => self.ch1.audsweep,
            0xFF11 => self.ch1.audlen,
            0xFF12 => self.ch1.audenv,
            0xFF13 => self.ch1.audlow,
            0xFF14 => self.ch1.audhigh,
            // ch2
            0xFF16 => self.ch2.audlen,
            0xFF17 => self.ch2.audenv,
            0xFF18 => self.ch2.audlow,
            0xFF19 => self.ch2.audhigh,
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            // ch1
            0xFF10 => self.ch1.audsweep = val,
            0xFF11 => {
                self.ch1.audlen = val;
                self.ch1.len = 64 - (val & 0x3F);
            }
            0xFF12 => {
                self.ch1.audenv = val;
                if !self.ch1.dac_enabled() {
                    self.ch1.enabled = false;
                }
            }
            0xFF13 => self.ch1.audlow = val,
            0xFF14 => {
                self.ch1.audhigh = val;
                // trigger if bit 7 set
                if (val >> 7) & 1 == 1 && self.ch1.dac_enabled() {
                    self.ch1.trigger();
                }
            }
            // ch2
            0xFF16 => {
                self.ch2.audlen = val;
                self.ch2.len = 64 - (val & 0x3F);
            }
            0xFF17 => {
                self.ch2.audenv = val;
                if !self.ch2.dac_enabled() {
                    self.ch2.enabled = false;
                }
            }
            0xFF18 => self.ch2.audlow = val,
            0xFF19 => {
                self.ch2.audhigh = val;
                // trigger if bit 7 set
                if (val >> 7) & 1 == 1 && self.ch2.dac_enabled() {
                    self.ch2.trigger();
                }
            }
            _ => {}
        }
    }
}
