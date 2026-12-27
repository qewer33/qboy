use crate::{bus::Interrupt, ppu::{Ppu, mode::PpuMode}};

impl Ppu {
    // stat helpers
    // ref: https://gbdev.io/pandocs/STAT.html#ff41--stat-lcd-status

    pub(super) fn update_stat_line(&mut self) {
        if !self.lcd_on {
            return;
        }
        
        let new_stat_line = self.calc_stat_line();
        if new_stat_line && !self.stat_line {
            self.irq.1 = Some(Interrupt::Stat);
        }
        self.stat_line = new_stat_line;
    }

    pub(super) fn calc_stat_line(&self) -> bool {
        (self.stat_ly_lyc() && self.ly == self.lyc)
            || (self.stat_oam_scan() && self.mode == PpuMode::OAMScan)
            || (self.stat_vblank() && self.mode == PpuMode::VBlank)
            || (self.stat_hblank() && self.mode == PpuMode::HBlank)
    }

    pub(super) fn stat_ly_lyc(&self) -> bool {
        (self.stat >> 6) & 1 == 1
    }

    pub(super) fn stat_oam_scan(&self) -> bool {
        (self.stat >> 5) & 1 == 1
    }

    pub(super) fn stat_vblank(&self) -> bool {
        (self.stat >> 4) & 1 == 1
    }

    pub(super) fn stat_hblank(&self) -> bool {
        (self.stat >> 3) & 1 == 1
    }
}
