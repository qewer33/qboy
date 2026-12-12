use crate::{bus::Interrupt, mem::Mem, ppu::mode::PpuMode};

mod lcdc;
mod mode;
mod scanline;
mod stat;

const DISPLAY_WIDTH: usize = 160;
const DISPLAY_HEIGHT: usize = 144;
const DISPLAY_PIXELS: usize = DISPLAY_WIDTH * DISPLAY_HEIGHT;
const VRAM_OFFSET: u16 = 0x8000;

pub struct Ppu {
    pub irq: (Option<Interrupt>, Option<Interrupt>), // interrupt flags (vblank & stat)
    pub framebuf: [u8; DISPLAY_PIXELS],              // main framebuffer read by the frontend
    pub frame_ready: bool,                           // frame ready signal read by the frotnend
    pub lcd_on: bool,
    pub mode: PpuMode,
    pub stat: u8,
    pub lcdc: u8, // lc enable register
    pub scy: u8,  // vertical scroll register
    pub scx: u8,  // horizontal scroll register
    pub ly: u8,   // line register
    pub lyc: u8,
    pub bgp: u8, // background palette register
    pub obp0: u8,
    pub obp1: u8,
    pub wx: u8,
    pub wy: u8,
    dots: u16,
    vram: [u8; 0x2000],
    pub oam: [u8; 0xA0],
    stat_line: bool,
    window_line: usize,
    window_flag: bool,
}

impl Default for Ppu {
    fn default() -> Self {
        Self {
            irq: (None, None),
            framebuf: [0; DISPLAY_PIXELS],
            frame_ready: false,
            lcd_on: true,
            mode: PpuMode::OAMScan,
            lcdc: 0x91,
            scy: 0,
            scx: 0,
            stat: 0x85,
            ly: 0,
            lyc: 0,
            bgp: 0xFC,
            obp0: 0,
            obp1: 0,
            dots: 0,
            wx: 0,
            wy: 0,
            vram: [0; 0x2000],
            oam: [0; 0xA0],
            stat_line: false,
            window_line: 0,
            window_flag: false,
        }
    }
}

impl Ppu {
    pub fn step(&mut self, tcycles: u16) {
        if self.lcd_on {
            for _ in 0..tcycles {
                // store previous mode
                let pmode = self.mode;
                // mode switch
                self.switch_mode();

                // raise vblank interrupt when entering vblank
                if self.mode == PpuMode::VBlank && pmode != self.mode {
                    self.irq.0 = Some(Interrupt::VBlank);
                }

                // raise stat interrupt on stat line rising edge
                let new_stat_line = self.calc_stat_line();
                if new_stat_line && !self.stat_line {
                    self.irq.1 = Some(Interrupt::Stat);
                }
                self.stat_line = new_stat_line;

                // draw scanline at end of drawing mode
                if self.mode == PpuMode::HBlank && pmode == PpuMode::DrawPixels {
                    self.draw_scanline();
                }

                // increment dot counter
                self.dots += 1;
            }
        }
    }
}

impl Mem for Ppu {
    fn read(&self, addr: u16) -> u8 {
        match addr {
            // vram
            0x8000..=0x9FFF => {
                if self.mode != PpuMode::DrawPixels {
                    self.vram[addr as usize - 0x8000]
                } else {
                    0xFF
                }
            }
            // oam
            0xFE00..=0xFE9F => {
                if self.mode != PpuMode::OAMScan && self.mode != PpuMode::DrawPixels {
                    self.oam[addr as usize - 0xFE00]
                } else {
                    0xFF
                }
            }
            // lcdc
            0xFF40 => self.lcdc,
            // stat
            0xFF41 => {
                let stat = self.stat & 0b0111_1000; // mask out lower 3 bits of stat
                let lyc_bit = if self.ly == self.lyc { 0b0000_0100 } else { 0 };
                0x80 | stat | lyc_bit | self.mode.to_u8() & 0x03
            }
            // scy
            0xFF42 => self.scy,
            // scx
            0xFF43 => self.scx,
            // ly
            0xFF44 => self.ly,
            // lyc
            0xFF45 => self.lyc,
            // bgp
            0xFF47 => self.bgp,
            // obp0
            0xFF48 => self.obp0,
            // obp1
            0xFF49 => self.obp1,
            // wy
            0xFF4A => self.wy,
            // wx
            0xFF4B => self.wx,
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            // vram
            0x8000..=0x9FFF => {
                if self.mode != PpuMode::DrawPixels {
                    self.vram[addr as usize - 0x8000] = val;
                }
            }
            // oam
            0xFE00..=0xFE9F => {
                if self.mode != PpuMode::OAMScan && self.mode != PpuMode::DrawPixels {
                    self.oam[addr as usize - 0xFE00] = val;
                }
            }
            // lcdc
            0xFF40 => {
                let plcdc = self.lcdc;
                self.lcdc = val;

                let plcd_on = plcdc & 0x80 != 0;
                let lcd_on = self.lcdc & 0x80 != 0;

                // lcd enabled
                if !plcd_on && lcd_on {
                    self.lcd_on = true;
                }
                // lcd disabled
                if plcd_on && !lcd_on {
                    self.lcd_on = false;
                    // clear framebuf
                    self.framebuf.fill(0);
                    // reset to top of frame
                    self.ly = 0;
                    self.mode = PpuMode::HBlank;
                    self.dots = 0;
                    self.stat_line = false;
                    self.window_line = 0;
                    self.window_flag = false;
                }
            }
            // stat
            0xFF41 => {
                let bottom_bits = self.stat & 0x07;
                self.stat = (val & 0x78) | bottom_bits;
            }
            // scy
            0xFF42 => self.scy = val,
            // scx
            0xFF43 => self.scx = val,
            // lyc
            0xFF45 => self.lyc = val,
            // bgp
            0xFF47 => self.bgp = val,
            // obp0
            0xFF48 => self.obp0 = val,
            // obp1
            0xFF49 => self.obp1 = val,
            // wy
            0xFF4A => self.wy = val,
            // wx
            0xFF4B => self.wx = val,
            _ => {}
        };
    }
}
