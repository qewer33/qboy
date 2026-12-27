use crate::{bus::Bus, cpu::Cpu, mem::Mem};

impl Cpu {
    /// mem read with M-cycle increment
    pub(super) fn read_cycle(&mut self, mem: &mut Bus, addr: u16) -> u8 {
        // increment mcycle
        self.mcycle += 1;
        // step the bus by 4 tcycles
        mem.step(4);
        // ROM fast path
        if addr < 0x8000 {
            return mem.cartridge.read(addr);
        }
        // peripherals may be behind, catch up before accessing them
        if mem.needs_catch_up(addr) {
            mem.catch_up();
        }

        mem.read(addr)
    }

    /// mem write with M-cycle increment
    pub(super) fn write_cycle(&mut self, mem: &mut Bus, addr: u16, val: u8) {
        // increment mcycle
        self.mcycle += 1;
        // step the bus by 4 tcycles
        mem.step(4);
        // peripherals may be behind, catch up before accessing them
        if mem.needs_catch_up(addr) {
            mem.catch_up();
        }

        mem.write(addr, val);
    }

    /// pass mcycles (used for matching missed instr cycles)
    #[inline]
    pub(super) fn pass_mcycles(&mut self, count: u8, mem: &mut Bus) {
        // increment mcycle by count
        self.mcycle += count;
        // step the bus by 4*mcycles
        mem.step(4 * count as u16);
    }

    /// set mcycles to a specific value
    #[inline]
    pub(super) fn ensure_mcycles(&mut self, count: u8, mem: &mut Bus) {
        // early return
        if self.mcycle == count {
            return;
        }
        // get old cycle count
        let p_mcycle = self.mcycle;
        // set mcycles to target
        self.mcycle = count;
        // step the bus by 4*(target-old)
        mem.step((self.mcycle as u16 - p_mcycle as u16) * 4);
    }
}
