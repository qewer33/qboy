use crate::ppu::{DISPLAY_WIDTH, Ppu, VRAM_OFFSET};

impl Ppu {
    pub(super) fn draw_scanline(&mut self) {
        let mut bg_line = self.scanline_background();
        self.scanline_window(&mut bg_line);
        self.scanline_sprite(bg_line);
    }

    pub(super) fn scanline_background(&mut self) -> [u8; DISPLAY_WIDTH] {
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
        let map_base = (self.lcdc_bg_tilemap() - VRAM_OFFSET) as usize;
        let unsigned_addr_mode = (self.lcdc >> 4) & 1 == 1;
        let fbuf_base = self.ly as usize * 160;

        // calculate shade palette
        let palette = [
            self.apply_palette(self.bgp, 0),
            self.apply_palette(self.bgp, 1),
            self.apply_palette(self.bgp, 2),
            self.apply_palette(self.bgp, 3),
        ];

        let row = &mut self.framebuf[fbuf_base..fbuf_base + DISPLAY_WIDTH];

        // define tile bytes early
        let mut lbyte = 0;
        let mut hbyte = 0;

        for x in 0..DISPLAY_WIDTH {
            // calculate horizontal scroll offsets
            let bg_x = (x as u8).wrapping_add(self.scx);

            // only lookup tile bytes when new tile
            if x == 0 || bg_x % 8 == 0 {
                // get tile from the tilemap
                let tile_col = (bg_x / 8) as usize;
                let map_index = tile_row * 32 + tile_col;

                let tile_id = self.vram[map_base + map_index];

                // get addressing mode from lcdc bit 4
                // ref: https://gbdev.io/pandocs/Tile_Data.html
                let tile_addr = if unsigned_addr_mode {
                    (tile_id as u16 * 16) as usize
                } else {
                    (0x1000 + (tile_id as i8) as i16 * 16) as usize
                };

                // get lbyte & hbyte and shift them by col
                lbyte = self.vram[tile_addr + pixel_row * 2];
                lbyte = lbyte << (bg_x % 8);
                hbyte = self.vram[tile_addr + pixel_row * 2 + 1];
                hbyte = hbyte << (bg_x % 8);
            }

            // get pixel color from the tile
            let lbit = lbyte >> 7;
            let hbit = hbyte >> 7;
            let color_id = (hbit << 1) | lbit;

            // next color
            lbyte = lbyte << 1;
            hbyte = hbyte << 1;

            // map color id to palette
            let shade = palette[color_id as usize];
            // set pixel color id in output array
            bg_line[x] = color_id;
            // set pixel shade in framebuffer
            row[x] = shade
        }

        bg_line
    }

    pub(super) fn scanline_window(&mut self, bg_line: &mut [u8; DISPLAY_WIDTH]) {
        // return early if bg or window disabled or window flag not set
        if !self.lcdc_bg_en() || !self.lcdc_window_en() || !self.window_flag {
            return;
        }

        // these values are fixed for each line
        let tile_row = self.window_line / 8; // row of the tile data
        let pixel_row = self.window_line % 8; // row of the pixel
        let map_base = (self.lcdc_window_tilemap() - VRAM_OFFSET) as usize;
        let unsigned_addr_mode = (self.lcdc >> 4) & 1 == 1;
        let fbuf_base = self.ly as usize * 160;

        // define tile bytes early
        let mut lbyte = 0;
        let mut hbyte = 0;

        // calculate shade palette
        let palette = [
            self.apply_palette(self.bgp, 0),
            self.apply_palette(self.bgp, 1),
            self.apply_palette(self.bgp, 2),
            self.apply_palette(self.bgp, 3),
        ];

        for x in 0..DISPLAY_WIDTH {
            // continue if pixel not visible
            if x + 7 < self.wx as usize {
                continue;
            }
            // apply offset to wx
            let bg_x = x + 7 - self.wx as usize;

            // only lookup tile bytes when new tile
            if x == 0 || bg_x % 8 == 0 {
                // get tile from the tilemap
                let tile_col = (bg_x / 8) as usize;
                let map_index = tile_row * 32 + tile_col;

                let tile_id = self.vram[map_base + map_index];

                // get addressing mode from lcdc bit 4
                // ref: https://gbdev.io/pandocs/Tile_Data.html
                let tile_addr = if unsigned_addr_mode {
                    (tile_id as u16 * 16) as usize
                } else {
                    (0x1000 + (tile_id as i8) as i16 * 16) as usize
                };

                lbyte = self.vram[tile_addr + pixel_row * 2];
                lbyte = lbyte << (bg_x % 8);
                hbyte = self.vram[tile_addr + pixel_row * 2 + 1];
                hbyte = hbyte << (bg_x % 8);
            }

            // get pixel color from the tile
            let lbit = lbyte >> 7;
            let hbit = hbyte >> 7;
            let color_id = (hbit << 1) | lbit;

            // next color
            lbyte = lbyte << 1;
            hbyte = hbyte << 1;

            // map color id to palette
            let shade = palette[color_id as usize];
            // set pixel color id in background line array
            bg_line[x] = color_id;
            // set pixel shade in framebuffer
            self.framebuf[fbuf_base + x] = shade;
        }

        // increment window line if window was on screen
        if self.wx < 167 && self.wy < 144 {
            self.window_line = self.window_line.wrapping_add(1);
        }
    }

    pub(super) fn scanline_sprite(&mut self, bg_line: [u8; DISPLAY_WIDTH]) {
        if !self.lcdc_obj_en() {
            return;
        }

        // loop in reverse so highest priority draws last
        for (_, s) in self.line_sprites[..self.line_sprite_count].iter().rev() {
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

            // calculate shade palette
            let plt = if dmg_plt { self.obp1 } else { self.obp0 };
            let palette = [
                self.apply_palette(plt, 0),
                self.apply_palette(plt, 1),
                self.apply_palette(plt, 2),
                self.apply_palette(plt, 3),
            ];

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

                // set sprite or bg shade based on priority
                let shade = if priority && bg_line[scr_x as usize] != 0 {
                    self.apply_palette(self.bgp, bg_line[scr_x as usize])
                } else {
                    palette[color_id as usize]
                };
                // set pixel shade in framebuffer
                self.framebuf[self.ly as usize * 160 + scr_x as usize] = shade;
            }
        }
    }

    pub(super) fn sprite_select(&self) -> ([(u8, [u8; 4]); 10], usize) {
        let mut sprites: [(u8, [u8; 4]); 10] = [(0, [0; 4]); 10];
        let mut count = 0;

        // go through each oam entry
        for i in 0..40 {
            let start_addr = i * 4;
            let y = self.oam[start_addr];
            let scr_y = y as i32 - 16;

            // add to out vec if on line
            if scr_y <= (self.ly as i32) && (self.ly as i32) < scr_y + self.lcdc_obj_size() as i32 {
                sprites[count] = (
                    i as u8,
                    [
                        self.oam[start_addr],
                        self.oam[start_addr + 1],
                        self.oam[start_addr + 2],
                        self.oam[start_addr + 3],
                    ],
                );
                count += 1;
            }

            // stop at 10
            if count == 10 {
                break;
            }
        }

        // sort by sprite x and index to emulate oam order priority
        sprites[..count].sort_unstable_by_key(|(i, s)| (s[1], *i));

        (sprites, count)
    }

    pub(super) fn apply_palette(&self, plt: u8, id: u8) -> u8 {
        (plt >> (id * 2)) & 0b11
    }
}
