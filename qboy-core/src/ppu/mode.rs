use crate::ppu::Ppu;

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

impl Ppu {
    pub(super) fn switch_mode(&mut self) {
        // next line
        if self.dots >= 456 {
            // advance line
            self.line = self.line.wrapping_add(1);
            // reset dots
            self.dots = 0;

            // fire frame ready at 144
            if self.line == 144 {
                self.frame_ready = true;
            }
            // reset ly at 154
            if self.line == 154 {
                self.line = 0;
            }
        }

        // line 153 ly quirk
        self.ly = self.line;
        if self.line == 153 && self.dots >= 4 {
            self.ly = 0;
        }

        // window check on line start
        if self.dots == 0 {
            if self.ly == self.wy {
                self.window_flag = true;
            }
        }

        // mode evaluation
        // vblank
        if self.line > 143 {
            self.mode = PpuMode::VBlank;
            // reset window flag and line at the start of frame
            self.window_line = 0;
            self.window_flag = false;
        } else {
            // OAM scan
            if self.dots < 80 {
                self.mode = PpuMode::OAMScan;
            }
            // pixel drawing (mode 3)
            if (80..(80 + self.draw_duration)).contains(&self.dots) {
                self.mode = PpuMode::DrawPixels;

                // calculate draw duration (mode 3 length)
                if self.dots == 80 {
                    self.draw_duration = 172 + (self.scx % 8) as u16;
                    if self.lcdc_bg_en()
                        && self.lcdc_window_en()
                        && self.window_flag
                        && self.wx < 167
                    {
                        self.draw_duration += 6; // plus 6 if window on this line
                    }
                    // plus 8 for each sprite
                    if self.lcdc_obj_en() {
                        (self.line_sprites, self.line_sprite_count) = self.sprite_select();
                        self.draw_duration += self.line_sprite_count as u16 * 8;
                    } else {
                        self.line_sprite_count = 0;
                    }
                    // round to multiple of 4
                    self.draw_duration = self.draw_duration.next_multiple_of(4);
                }
            }
            // hblank
            if ((80 + self.draw_duration)..456).contains(&self.dots) {
                self.mode = PpuMode::HBlank;
            }
        }
    }
}
