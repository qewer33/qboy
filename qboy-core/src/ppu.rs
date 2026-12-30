use alloc::boxed::Box;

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
    pub framebuf: Box<[u8; DISPLAY_PIXELS]>,         // main framebuffer read by the frontend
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
    next_dots: u16, // holds the dot count of the next even
    vram: Box<[u8; 0x2000]>,
    pub oam: [u8; 0xA0],
    line: u8,                          // the actual line (for ly 153 quirk)
    line_sprites: [(u8, [u8; 4]); 10], // sprites on the line
    line_sprite_count: usize,          // sprite count on the line
    stat_line: bool,
    window_line: usize,
    window_flag: bool,
    draw_duration: u16, // mode 3 duration
}

impl Default for Ppu {
    fn default() -> Self {
        Self {
            irq: (None, None),
            framebuf: Box::new([0; DISPLAY_PIXELS]),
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
            next_dots: 0,
            wx: 0,
            wy: 0,
            vram: Box::new([0; 0x2000]),
            oam: [0; 0xA0],
            line: 0,
            line_sprites: [(0, [0; 4]); 10],
            line_sprite_count: 0,
            stat_line: false,
            window_line: 0,
            window_flag: false,
            draw_duration: 172,
        }
    }
}

impl Ppu {
    // inline early return
    #[inline]
    pub fn step(&mut self, tcycles: u16) {
        if !self.lcd_on {
            return;
        }

        if self.dots + tcycles <= self.next_dots {
            self.dots += tcycles;
            return;
        }

        self.step_events(tcycles);
    }

    // the actual step function not inlined
    #[inline(never)]
    fn step_events(&mut self, tcycles: u16) {
        // jump to event
        let dist = self.next_dots - self.dots;
        self.dots = self.next_dots;
        let tcycles = tcycles - dist;

        for _ in 0..(tcycles / 4) {
            // store previous mode
            let pmode = self.mode;
            // mode switch
            self.switch_mode();

            // raise vblank interrupt when entering vblank
            if self.mode == PpuMode::VBlank && pmode != self.mode {
                self.irq.0 = Some(Interrupt::VBlank);
            }

            // raise stat interrupt on stat line rising edge
            self.update_stat_line();

            // draw scanline at end of drawing mode
            if self.mode == PpuMode::HBlank && pmode == PpuMode::DrawPixels {
                self.draw_scanline();
            }

            // increment dot counter
            self.dots += 4;
        }

        let hblank_start = 80 + self.draw_duration;

        self.next_dots = if self.dots == 0 {
            0
        } else if self.line == 153 && self.dots <= 4 {
            4 // ly line 153 quirk
        } else if self.dots <= 80 {
            80
        } else if self.dots <= hblank_start {
            hblank_start
        } else if self.dots <= 456 {
            456
        } else {
            0
        };
    }

    pub fn cycles_until_event(&self) -> u16 {
        if !self.lcd_on {
            456
        } else {
            self.next_dots - self.dots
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
                    self.line = 0;
                    self.mode = PpuMode::HBlank;
                    self.dots = 0;
                    self.next_dots = 0;
                    self.stat_line = false;
                    self.window_line = 0;
                    self.window_flag = false;
                }
            }
            // stat
            0xFF41 => {
                // spurious hardware quirk interrupt
                self.stat |= 0x78;
                self.update_stat_line();
                // correct interrupt
                let bottom_bits = self.stat & 0x07;
                self.stat = (val & 0x78) | bottom_bits;
                self.update_stat_line();
            }
            // scy
            0xFF42 => self.scy = val,
            // scx
            0xFF43 => self.scx = val,
            // lyc
            0xFF45 => {
                self.lyc = val;
                self.update_stat_line();
            }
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
