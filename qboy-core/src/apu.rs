use alloc::vec::Vec;

use crate::{
    apu::{noise_channel::NoiseChannel, square_channel::SquareChannel, wave_channel::WaveChannel},
    mem::Mem,
};

mod noise_channel;
mod square_channel;
mod wave_channel;

#[derive(Default)]
pub struct Apu {
    pub disable_emulate: bool,
    pub samples: Vec<f32>,
    // registers
    pub audvol: u8,
    pub audterm: u8,
    pub audena: u8,
    // channels
    pub ch1: SquareChannel,
    pub ch2: SquareChannel,
    pub ch3: WaveChannel,
    pub ch4: NoiseChannel,
    // state
    dec_cycles: u16, // audio decimation cycle counter
    seq_cycles: u16, // frame sequencer cycle counter
    seq_step: u8,    // frame sequencer step
    capacitor: f32,  // high pass filter cap
}

impl Apu {
    pub fn step(&mut self, tcycles: u16) {
        if self.disable_emulate {
            return;
        }

        for _ in 0..tcycles {
            // increment interal cycle counters
            self.dec_cycles = self.dec_cycles.wrapping_add(1);
            self.seq_cycles = self.seq_cycles.wrapping_add(1);

            let ch1_out = self.ch1.step_once();
            let ch2_out = self.ch2.step_once();
            let ch3_out = self.ch3.step_once();
            let ch4_out = self.ch4.step_once();

            // frame sequencer step
            if self.seq_cycles >= 8192 {
                match self.seq_step {
                    0 => {
                        self.ch1.step_len();

                        self.ch2.step_len();

                        self.ch3.step_len();

                        self.ch4.step_len();
                    }
                    2 => {
                        self.ch1.step_len();
                        self.ch1.step_sweep();

                        self.ch2.step_len();

                        self.ch3.step_len();

                        self.ch4.step_len();
                    }
                    4 => {
                        self.ch1.step_len();

                        self.ch2.step_len();

                        self.ch3.step_len();

                        self.ch4.step_len();
                    }
                    6 => {
                        self.ch1.step_len();
                        self.ch1.step_sweep();

                        self.ch2.step_len();

                        self.ch3.step_len();

                        self.ch4.step_len();
                    }
                    7 => {
                        self.ch1.step_env();

                        self.ch2.step_env();

                        self.ch4.step_env();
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
                let mixed_out = (ch1_out + ch2_out + ch3_out + ch4_out) as f32 / 60.;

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
            // ch1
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
            // ch3
            0xFF1A => self.ch3.audena,
            0xFF1B => self.ch3.audlen,
            0xFF1C => self.ch3.audlevel,
            0xFF1D => self.ch3.audlow,
            0xFF1E => self.ch3.audhigh,
            0xFF30..=0xFF3F => self.ch3.waveram[addr as usize - 0xFF30],
            // ch4
            0xFF20 => self.ch4.audlen,
            0xFF21 => self.ch4.audenv,
            0xFF22 => self.ch4.audpoly,
            0xFF23 => self.ch4.audgo,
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
            // ch3
            0xFF1A => {
                self.ch3.audena = val;
                if !self.ch3.dac_enabled() {
                    self.ch3.enabled = false;
                }
            }
            0xFF1B => {
                self.ch3.audlen = val;
                self.ch3.len = 256 - val as u16;
            }
            0xFF1C => self.ch3.audlevel = val,
            0xFF1D => self.ch3.audlow = val,
            0xFF1E => {
                self.ch3.audhigh = val;
                // trigger if bit 7 set
                if (val >> 7) & 1 == 1 && self.ch3.dac_enabled() {
                    self.ch3.trigger();
                }
            }
            0xFF30..=0xFF3F => self.ch3.waveram[addr as usize - 0xFF30] = val,
            // ch4
            0xFF20 => {
                self.ch4.audlen = val;
                self.ch4.len = 64 - (val & 0x3F);
            }
            0xFF21 => {
                self.ch4.audenv = val;
                if !self.ch4.dac_enabled() {
                    self.ch4.enabled = false;
                }
            }
            0xFF22 => self.ch4.audpoly = val,
            0xFF23 => {
                self.ch4.audgo = val;
                // trigger if bit 7 set
                if (val >> 7) & 1 == 1 && self.ch4.dac_enabled() {
                    self.ch4.trigger();
                }
            }
            _ => {}
        }
    }
}
