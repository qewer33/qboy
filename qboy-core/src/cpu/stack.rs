use crate::{bus::Bus, cpu::Cpu, mem::Mem};

impl Cpu {
    pub(super) fn stack_push16(&mut self, mem: &mut Bus, val: u16) {
        // get high and low bytes
        let high = (val >> 8) as u8;
        let low = val as u8;

        // push addr to stack (high first then low)
        self.regs.sp = self.regs.sp.wrapping_sub(1);
        self.write_cycle(mem, self.regs.sp, high);
        self.regs.sp = self.regs.sp.wrapping_sub(1);
        self.write_cycle(mem, self.regs.sp, low);
    }

    pub(super) fn stack_pop16(&mut self, mem: &mut Bus) -> u16 {
        // pop from stack (low first then high)
        let low = self.read_cycle(mem, self.regs.sp);
        self.regs.sp = self.regs.sp.wrapping_add(1);
        let high = self.read_cycle(mem, self.regs.sp);
        self.regs.sp = self.regs.sp.wrapping_add(1);

        // merge high and low
        (high as u16) << 8 | low as u16
    }

    /// add a signed value to SP
    pub(super) fn stack_add_signed(&mut self, n: i8) -> u16 {
        let sp = self.regs.sp;
        let offset = n as u8;

        // calculate flags
        let hcarry = (sp & 0x0F) + (offset as u16 & 0x0F) > 0x0F;
        let carry = (sp & 0xFF) + (offset as u16) > 0xFF;
        self.regs.set_flags(false, false, hcarry, carry);

        // calculate res
        sp.wrapping_add_signed(n as i16)
    }
}
