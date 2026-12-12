use crate::ppu::Ppu;

impl Ppu {
    // lcdc helpers
    // ref: https://gbdev.io/pandocs/LCDC.html#ff40--lcdc-lcd-control

    pub(super) fn lcdc_lcd_ppu_en(&self) -> bool {
        (self.lcdc >> 7) & 1 == 1
    }

    pub(super) fn lcdc_window_tilemap(&self) -> u16 {
        if (self.lcdc >> 6) & 1 == 1 {
            0x9C00
        } else {
            0x9800
        }
    }

    pub(super) fn lcdc_window_en(&self) -> bool {
        (self.lcdc >> 5) & 1 == 1
    }

    pub(super) fn lcdc_bg_tilemap(&self) -> u16 {
        if (self.lcdc >> 3) & 1 == 1 {
            0x9C00
        } else {
            0x9800
        }
    }

    pub(super) fn lcdc_obj_size(&self) -> u8 {
        if (self.lcdc >> 2) & 1 == 1 { 16 } else { 8 }
    }

    pub(super) fn lcdc_obj_en(&self) -> bool {
        (self.lcdc >> 1) & 1 == 1
    }

    pub(super) fn lcdc_bg_en(&self) -> bool {
        self.lcdc & 1 == 1
    }
}
