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
}
