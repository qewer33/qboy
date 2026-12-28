use crate::{bus::Bus, cpu::registers::Registers, mem::Mem, qboy::QBoyResult};

mod alu;
mod cycle;
mod exec;
mod exec_prefix;
pub mod registers;
mod stack;

/// enum for handling the one instruction ime enable delay
#[derive(PartialEq, Eq)]
enum ImePendingState {
    NotPending,
    Pending,
    EnableAfter,
}

/// the main DMG-CPU processing unit.
/// owns registers and handles fetch/decode/execute
pub struct Cpu {
    pub regs: Registers,
    pub mcycle: u8,   // M-cycle count
    pub halted: bool, // halt state
    pub ime: bool,    // IME control flag
    ime_pending: ImePendingState,
    halt_bug: bool,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            regs: Registers::after_boot(),
            mcycle: 0,
            halted: false,
            ime: true,
            ime_pending: ImePendingState::NotPending,
            halt_bug: false,
        }
    }

    /// reset the cpu
    pub fn reset(&mut self) {
        self.regs = Registers::after_boot();
    }

    /// step the cpu
    pub fn step(&mut self, mem: &mut Bus) -> QBoyResult<u8> {
        // handle pending ime enable
        if self.ime_pending == ImePendingState::Pending {
            self.ime_pending = ImePendingState::EnableAfter;
        }

        // reset cycle before step
        self.mcycle = 0;

        // store previous pc
        let pc = self.regs.pc;

        // interrupt handling
        if self.handle_interrupts(mem) {
            return Ok(self.mcycle);
        }

        if !self.halted {
            // fetch & execute
            let opcode = self.fetch(mem);
            // restore previous pc on error
            if let Err(err) = self.exec(opcode, mem) {
                self.regs.pc = pc;
                return Err(err);
            }
            // enable ime if pending
            if self.ime_pending == ImePendingState::EnableAfter {
                self.ime = true;
                self.ime_pending = ImePendingState::NotPending;
            }
        } else {
            // skip straight to next event
            self.pass_mcycles(mem.mcycles_until_event(), mem);
        }

        Ok(self.mcycle)
    }

    /// interrupt handler
    #[inline]
    fn handle_interrupts(&mut self, mem: &mut Bus) -> bool {
        let pending = mem.ie & mem.iflag & 0x1F; // interrupt pending if bit set on both ie & if

        if pending == 0 {
            return false;
        }
        self.halted = false; // interrupt wakes from halt even if ime off

        if !self.ime {
            return false;
        }

        // service interrupt
        self.service_interrupt(pending, mem);

        true
    }

    #[inline(never)]
    fn service_interrupt(&mut self, pending: u8, mem: &mut Bus) {
        self.ime = false;

        let ret = if self.halt_bug {
            // back to halt if halt bug
            self.halt_bug = false;
            self.regs.pc.wrapping_sub(1)
        } else {
            self.regs.pc
        };

        self.pass_mcycles(2, mem);

        // push high byte of pc
        self.regs.sp = self.regs.sp.wrapping_sub(1);
        self.write_cycle(mem, self.regs.sp, (ret >> 8) as u8);

        // read ie between the two pushes
        let temp_ie = mem.ie;

        // push low byte of pc
        self.regs.sp = self.regs.sp.wrapping_sub(1);
        self.write_cycle(mem, self.regs.sp, ret as u8);

        // calculate pending again, higher priority interrupt may have arrived
        let pending = temp_ie & mem.iflag & 0x1F;

        if pending == 0 {
            // interrupt got cancelled
            self.regs.pc = 0x0000;
        } else {
            let bit = pending.trailing_zeros(); // lowest bit is highest priority
            mem.iflag &= !(1 << bit); // clear interrupt flag
            self.regs.pc = 0x0040 + (bit as u16) * 8; // 40, 48, 50, 58, 60
        }
        self.ensure_mcycles(5, mem);
    }

    /// fetch the byte at pc
    fn fetch(&mut self, mem: &mut Bus) -> u8 {
        // get the byte at pc
        let byte = self.read_cycle(mem, self.regs.pc);
        if self.halt_bug {
            // fail to increment pc if halt bug
            self.halt_bug = false;
        } else {
            // increment pc
            self.regs.pc = self.regs.pc.wrapping_add(1);
        }

        byte
    }

    /// fetch a 16 bit little endian value at pc
    fn fetch16(&mut self, mem: &mut Bus) -> u16 {
        // get low first then high
        let low = self.fetch(mem);
        let high = self.fetch(mem);

        // combine as little endian
        (high as u16) << 8 | low as u16
    }
}
