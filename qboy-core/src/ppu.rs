use crate::{bus::Interrupt, mem::Mem, ppu::PpuMode::OAMScan};

const DISPLAY_WIDTH: usize = 160;
const DISPLAY_HEIGHT: usize = 144;
const DISPLAY_PIXELS: usize = DISPLAY_WIDTH * DISPLAY_HEIGHT;
const VRAM_OFFSET: u16 = 0x8000;

#[derive(Default, PartialEq, Clone, Copy, Debug)]
pub enum PpuMode {
    HBlank,
    VBlank,
    DrawPixels,
    #[default]
    OAMScan,
}

impl PpuMode {
    pub fn from_u8(mode: u8) -> Self {
        match mode {
            0 => Self::HBlank,
            1 => Self::VBlank,
            2 => Self::OAMScan,
            3 => Self::DrawPixels,
            _ => unreachable!(),
        }
    }

    pub fn to_u8(&self) -> u8 {
        match self {
            Self::HBlank => 0,
            Self::VBlank => 1,
            Self::OAMScan => 2,
            Self::DrawPixels => 3,
        }
    }
}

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

    fn switch_mode(&mut self) {
        let draw_duration = 172;

        // next line
        if self.dots >= 456 {
            // advance line
            self.ly = self.ly.wrapping_add(1);
            // reset dots
            self.dots = 0;

            // fire frame ready at 144
            if self.ly == 144 {
                self.frame_ready = true;
            }
            // reset ly at 154
            if self.ly == 154 {
                self.ly = 0;
            }
        }

        // window check on line start
        if self.dots == 0 {
            if self.ly == self.wy {
                self.window_flag = true;
            }
        }

        // mode evaluation
        // vblank
        if self.ly > 143 {
            self.mode = PpuMode::VBlank;
            // reset window flag and line at the start of frame
            self.window_line = 0;
            self.window_flag = false;
        } else {
            // OAM scan
            if self.dots < 80 {
                self.mode = PpuMode::OAMScan;
            }
            // pixel drawing
            if (80..(80 + draw_duration)).contains(&self.dots) {
                self.mode = PpuMode::DrawPixels;
            }
            // hblank
            if ((80 + draw_duration)..456).contains(&self.dots) {
                self.mode = PpuMode::HBlank;
            }
        }
    }

    fn draw_scanline(&mut self) {
        let mut bg_line = self.scanline_background();
        self.scanline_window(&mut bg_line);
        self.scanline_sprite(bg_line);
    }

    fn scanline_background(&mut self) -> [u8; DISPLAY_WIDTH] {
        let mut bg_line: [u8; DISPLAY_WIDTH] = [0; DISPLAY_WIDTH];

        // return early if bg disabled adn zero out framebuf line
        if !self.lcdc_bg_en() {
            let index = self.ly as usize * 160;
            self.framebuf[index..(index + DISPLAY_WIDTH)].fill(0);
            return bg_line;
        }

        // these values are fixed for each line
        let bg_y = self.ly.wrapping_add(self.scy) as usize; // vertical scroll offset
        let tile_row = bg_y / 8; // row of the tile data
        let pixel_row = bg_y % 8; // row of the pixel

        for x in 0..DISPLAY_WIDTH {
            // calculate horizontal scroll offsets
            let bg_x = (x as u8).wrapping_add(self.scx);

            // get tile from the tilemap
            let tile_col = (bg_x / 8) as usize;
            let map_index = tile_row * 32 + tile_col;

            let map_base = (self.lcdc_bg_tilemap() - VRAM_OFFSET) as usize;
            let tile_id = self.vram[map_base + map_index];

            // get addressing mode from lcdc bit 4
            // ref: https://gbdev.io/pandocs/Tile_Data.html
            let unsigned_addr_mode = (self.lcdc >> 4) & 1 == 1;
            let tile_addr = if unsigned_addr_mode {
                (tile_id as u16 * 16) as usize
            } else {
                (0x1000 + (tile_id as i8) as i16 * 16) as usize
            };

            let lbyte = self.vram[tile_addr + pixel_row * 2];
            let hbyte = self.vram[tile_addr + pixel_row * 2 + 1];

            // get pixel color from the tile
            let bit_pos = 7 - bg_x % 8; // 7 - col
            let lbit = (lbyte >> bit_pos) & 1;
            let hbit = (hbyte >> bit_pos) & 1;
            let color_id = (hbit << 1) | lbit;

            // map color id to palette
            let shade = self.apply_palette(self.bgp, color_id);
            // set pixel color id in output array
            bg_line[x] = color_id;
            // set pixel shade in framebuffer
            self.framebuf[self.ly as usize * 160 + x] = shade;
        }

        bg_line
    }

    fn scanline_window(&mut self, bg_line: &mut [u8; DISPLAY_WIDTH]) {
        // return early if bg or window disabled or window flag not set
        if !self.lcdc_bg_en() || !self.lcdc_window_en() || !self.window_flag {
            return;
        }

        // these values are fixed for each line
        let tile_row = self.window_line / 8; // row of the tile data
        let pixel_row = self.window_line % 8; // row of the pixel

        for x in 0..DISPLAY_WIDTH {
            // continue if pixel not visible
            if x + 7 < self.wx as usize {
                continue;
            }
            // apply offset to wx
            let bg_x = x + 7 - self.wx as usize;

            // get tile from the tilemap
            let tile_col = (bg_x / 8) as usize;
            let map_index = tile_row * 32 + tile_col;

            let map_base = (self.lcdc_window_tilemap() - VRAM_OFFSET) as usize;
            let tile_id = self.vram[map_base + map_index];

            // get addressing mode from lcdc bit 4
            // ref: https://gbdev.io/pandocs/Tile_Data.html
            let unsigned_addr_mode = (self.lcdc >> 4) & 1 == 1;
            let tile_addr = if unsigned_addr_mode {
                (tile_id as u16 * 16) as usize
            } else {
                (0x1000 + (tile_id as i8) as i16 * 16) as usize
            };

            let lbyte = self.vram[tile_addr + pixel_row * 2];
            let hbyte = self.vram[tile_addr + pixel_row * 2 + 1];

            // get pixel color from the tile
            let bit_pos = 7 - bg_x % 8; // 7 - col
            let lbit = (lbyte >> bit_pos) & 1;
            let hbit = (hbyte >> bit_pos) & 1;
            let color_id = (hbit << 1) | lbit;

            // map color id to palette
            let shade = self.apply_palette(self.bgp, color_id);
            // set pixel color id in background line array
            bg_line[x] = color_id;
            // set pixel shade in framebuffer
            self.framebuf[self.ly as usize * 160 + x] = shade;
        }

        // increment window line if window was on screen
        if self.wx < 167 && self.wy < 144 {
            self.window_line = self.window_line.wrapping_add(1);
        }
    }

    fn scanline_sprite(&mut self, bg_line: [u8; DISPLAY_WIDTH]) {
        if !self.lcdc_obj_en() {
            return;
        }

        let sprites = self.sprite_select();

        // track pixels that shuld be behind bg
        let mut behind_bg: [bool; DISPLAY_WIDTH] = [false; DISPLAY_WIDTH];

        // loop in reverse so highest priority draws last
        for (_, s) in sprites.iter().rev() {
            let y = s[0];
            let x = s[1];
            let mut id = s[2];
            if self.lcdc_obj_size() == 16 {
                id = id & 0xFE;
            }
            let attr = s[3];

            // parse attribute bits
            let priority = (attr >> 7) & 1 != 0;
            let y_flip = (attr >> 6) & 1 != 0;
            let x_flip = (attr >> 5) & 1 != 0;
            let dmg_plt = (attr >> 4) & 1 != 0;

            let mut row = self.ly + 16 - y;
            if y_flip {
                row = self.lcdc_obj_size() as u8 - 1 - row;
            }
            let sprite_addr = (id as u16 * 16) as usize;

            let lbyte = self.vram[sprite_addr + row as usize * 2];
            let hbyte = self.vram[sprite_addr + row as usize * 2 + 1];

            // each col in sprite
            for col in 0..8 {
                let scr_x = x as i32 - 8 + col;
                // skip if outside screen bounds
                if scr_x < 0 || scr_x > 159 {
                    continue;
                }

                // calculate pixel color id
                let bit_pos = if x_flip { col } else { 7 - col };
                let lbit = (lbyte >> bit_pos) & 1;
                let hbit = (hbyte >> bit_pos) & 1;
                let color_id = (hbit << 1) | lbit;

                // id 0 is transparent
                if color_id == 0 {
                    continue;
                }

                // flag behind bg if bg priority
                behind_bg[scr_x as usize] = priority;

                // get palette from attr
                let plt = if dmg_plt { self.obp1 } else { self.obp0 };
                let shade = self.apply_palette(plt, color_id);
                // set pixel shade in framebuffer
                self.framebuf[self.ly as usize * 160 + scr_x as usize] = shade;
            }
        }

        // bg priority pass
        for x in 0..DISPLAY_WIDTH {
            if behind_bg[x] && bg_line[x] != 0 {
                let shade = self.apply_palette(self.bgp, bg_line[x]);
                // set pixel shade in framebuffer
                self.framebuf[self.ly as usize * 160 + x] = shade;
            }
        }
    }

    fn sprite_select(&self) -> Vec<(u8, [u8; 4])> {
        let mut sprites = vec![];

        // go through each oam entry
        for i in 0..40 {
            let start_addr = i * 4;
            let y = self.oam[start_addr];
            let scr_y = y as i32 - 16;

            // add to out vec if on line
            if scr_y <= (self.ly as i32) && (self.ly as i32) < scr_y + self.lcdc_obj_size() as i32 {
                sprites.push((
                    i as u8,
                    [
                        self.oam[start_addr],
                        self.oam[start_addr + 1],
                        self.oam[start_addr + 2],
                        self.oam[start_addr + 3],
                    ],
                ));
            }

            // stop at 10
            if sprites.len() == 10 {
                break;
            }
        }

        // sort by sprite x to emulate oam order priority
        sprites.sort_by(|a, b| a.1[1].cmp(&b.1[1]));

        sprites
    }

    fn apply_palette(&self, plt: u8, id: u8) -> u8 {
        (plt >> (id * 2)) & 0b11
    }

    // lcdc helpers
    // ref: https://gbdev.io/pandocs/LCDC.html#ff40--lcdc-lcd-control

    fn lcdc_lcd_ppu_en(&self) -> bool {
        (self.lcdc >> 7) & 1 == 1
    }

    fn lcdc_window_tilemap(&self) -> u16 {
        if (self.lcdc >> 6) & 1 == 1 {
            0x9C00
        } else {
            0x9800
        }
    }

    fn lcdc_window_en(&self) -> bool {
        (self.lcdc >> 5) & 1 == 1
    }

    fn lcdc_bg_tilemap(&self) -> u16 {
        if (self.lcdc >> 3) & 1 == 1 {
            0x9C00
        } else {
            0x9800
        }
    }

    fn lcdc_obj_size(&self) -> u8 {
        if (self.lcdc >> 2) & 1 == 1 { 16 } else { 8 }
    }

    fn lcdc_obj_en(&self) -> bool {
        (self.lcdc >> 1) & 1 == 1
    }

    fn lcdc_bg_en(&self) -> bool {
        self.lcdc & 1 == 1
    }

    // stat helpers
    // ref: https://gbdev.io/pandocs/STAT.html#ff41--stat-lcd-status

    fn calc_stat_line(&self) -> bool {
        (self.stat_ly_lyc() && self.ly == self.lyc)
            || (self.stat_oam_scan() && self.mode == PpuMode::OAMScan)
            || (self.stat_vblank() && self.mode == PpuMode::VBlank)
            || (self.stat_hblank() && self.mode == PpuMode::HBlank)
    }

    fn stat_ly_lyc(&self) -> bool {
        (self.stat >> 6) & 1 == 1
    }

    fn stat_oam_scan(&self) -> bool {
        (self.stat >> 5) & 1 == 1
    }

    fn stat_vblank(&self) -> bool {
        (self.stat >> 4) & 1 == 1
    }

    fn stat_hblank(&self) -> bool {
        (self.stat >> 3) & 1 == 1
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
