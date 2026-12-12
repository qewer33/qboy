use crate::{
    bus::Bus,
    cpu::{Cpu, ImePendingState},
    qboy::{QBoyErr, QBoyResult},
};

impl Cpu {
    /// decode & execute
    ///
    /// opcode ref: https://izik1.github.io/gbops/
    pub(super) fn exec(&mut self, opcode: u8, mem: &mut Bus) -> QBoyResult<()> {
        match opcode {
            // misc instructions
            // NOP
            0x00 => {
                return Ok(());
            }
            // HALT
            0x76 => {
                if !self.ime && mem.ie & mem.iflag != 0 {
                    self.halt_bug = true;
                } else {
                    self.halted = true;
                }
            }
            // EI
            0xFB => {
                if self.ime_pending == ImePendingState::NotPending {
                    self.ime_pending = ImePendingState::Pending;
                }
            }
            // DI
            0xF3 => {
                self.ime = false;
                self.ime_pending = ImePendingState::NotPending;
            }

            // load instructions
            // LD r8 r8
            0x40..=0x7F if opcode != 0x76 => {
                // get reg bits
                let dest_bits = (opcode >> 3) & 0x07;
                let src_bits = opcode & 0x07;
                // write src val to dst
                let val = self.read_reg_bits(mem, src_bits);
                self.write_reg_bits(mem, dest_bits, val);
            }
            // LD r8 u8
            0x00..=0x3F if (opcode & 0x07) == 0x06 => {
                // get reg bits
                let dest_bits = (opcode >> 3) & 0x07;
                // fetch operand
                let val = self.fetch(mem);
                // write val to dst
                self.write_reg_bits(mem, dest_bits, val);
            }
            // LD r16 u16
            0x00..=0x3F if (opcode & 0x0F) == 0x01 => {
                // get reg16 bits
                let dest_bits = (opcode >> 4) & 0x03;
                // fetch operand
                let val = self.fetch16(mem);
                // write val to dst
                self.write_reg16_bits(dest_bits, val);
            }
            // LD a (bc)
            0x0A => {
                // get value at bc
                let val = self.read_cycle(mem, self.regs.bc());
                // set a to val
                self.regs.a = val;
            }
            // LD a (de)
            0x1A => {
                // get value at bc
                let val = self.read_cycle(mem, self.regs.de());
                // set a to val
                self.regs.a = val;
            }
            // LD a (hl+)
            0x2A => {
                // get value at hl
                let val = self.read_cycle(mem, self.regs.hl());
                // increment hl
                self.regs.set_hl(self.regs.hl().wrapping_add(1));
                // set a to val
                self.regs.a = val;
            }
            // LD a (hl-)
            0x3A => {
                // get value at hl
                let val = self.read_cycle(mem, self.regs.hl());
                // decrement hl
                self.regs.set_hl(self.regs.hl().wrapping_sub(1));
                // set a to val
                self.regs.a = val;
            }
            // LD (bc) a
            0x02 => {
                // write value of a to bc addr
                self.write_cycle(mem, self.regs.bc(), self.regs.a);
            }
            // LD (de) a
            0x12 => {
                // write value of a to de addr
                self.write_cycle(mem, self.regs.de(), self.regs.a);
            }
            // LD (hl+) a
            0x22 => {
                // write value of a to hl addr
                self.write_cycle(mem, self.regs.hl(), self.regs.a);
                // increment hl
                self.regs.set_hl(self.regs.hl().wrapping_add(1));
            }
            // LD (hl-) a
            0x32 => {
                // write value of a to hl addr
                self.write_cycle(mem, self.regs.hl(), self.regs.a);
                // decrement hl
                self.regs.set_hl(self.regs.hl().wrapping_sub(1));
            }
            // LD (u16) a
            0xEA => {
                // get operand
                let addr = self.fetch16(mem);
                // write value of a to addr
                self.write_cycle(mem, addr, self.regs.a);
                self.ensure_mcycles(4, mem);
            }
            // LD a (u16)
            0xFA => {
                // get operand
                let addr = self.fetch16(mem);
                // get value
                let val = self.read_cycle(mem, addr);
                // write value to a
                self.regs.a = val;
                self.ensure_mcycles(4, mem);
            }
            // LD (FF00+u8) a
            // LDH u8 a
            0xE0 => {
                // get operand
                let addr_off = self.fetch(mem);
                // write value of a to addr
                self.write_cycle(mem, 0xFF00 + (addr_off as u16), self.regs.a);
                self.ensure_mcycles(3, mem);
            }
            // LD a (FF00+u8)
            // LDH a u8
            0xF0 => {
                // get operand
                let addr_off = self.fetch(mem);
                // get value
                let val = self.read_cycle(mem, 0xFF00 + (addr_off as u16));
                // write value to a
                self.regs.a = val;
                self.ensure_mcycles(3, mem);
            }
            // LD (FF00+c) a
            // LDH (c) a
            0xE2 => {
                // write value of a to addr
                self.write_cycle(mem, 0xFF00 + (self.regs.c as u16), self.regs.a);
                self.ensure_mcycles(2, mem);
            }
            // LD a (FF00+c)
            // LDH a (c)
            0xF2 => {
                // get value
                let val = self.read_cycle(mem, 0xFF00 + (self.regs.c as u16));
                // write value to a
                self.regs.a = val;
                self.ensure_mcycles(2, mem);
            }

            // jumps & subroutine instructions
            // JP u16
            0xC3 => {
                // set pc to operand
                self.regs.pc = self.fetch16(mem);
                self.ensure_mcycles(4, mem);
            }
            // JP hl
            0xE9 => {
                // set pc to hl
                self.regs.pc = self.regs.hl();
            }
            // JP cond u16
            0xC2 | 0xCA | 0xD2 | 0xDA => {
                // get condition bits
                let cond_bits = (opcode >> 3) & 0x03;

                if self.check_jmp_condition(cond_bits) {
                    // set PC to operand
                    self.regs.pc = self.fetch16(mem);
                    self.ensure_mcycles(4, mem);
                } else {
                    // increment PC over operand
                    self.regs.pc = self.regs.pc.wrapping_add(2);
                    self.ensure_mcycles(3, mem);
                }
            }
            // JR i8
            0x18 => {
                // get operand as signed
                let offset = i8::from_ne_bytes([self.fetch(mem)]);
                // apply offset to PC
                self.regs.pc = self.regs.pc.wrapping_add_signed(offset as i16);
                self.ensure_mcycles(3, mem);
            }
            // JR cond i8
            0x20 | 0x28 | 0x30 | 0x38 => {
                // get condition bits
                let cond_bits = (opcode >> 3) & 0x03;

                if self.check_jmp_condition(cond_bits) {
                    // get operand as signed
                    let offset = i8::from_ne_bytes([self.fetch(mem)]);
                    // apply offset to PC
                    self.regs.pc = self.regs.pc.wrapping_add_signed(offset as i16);
                    self.ensure_mcycles(3, mem);
                } else {
                    // increment PC over operand
                    self.regs.pc = self.regs.pc.wrapping_add(1);
                    self.ensure_mcycles(2, mem);
                }
            }
            // CALL u16
            0xCD => {
                // get operand
                let addr = self.fetch16(mem);
                // push return addr (PC) to stack
                self.stack_push16(mem, self.regs.pc);
                // set PC to operand
                self.regs.pc = addr;
                self.ensure_mcycles(6, mem);
            }
            // CALL cond u16
            0xC4 | 0xCC | 0xD4 | 0xDC => {
                // get condition bits
                let cond_bits = (opcode >> 3) & 0x03;

                if self.check_jmp_condition(cond_bits) {
                    // get operand
                    let addr = self.fetch16(mem);
                    // push return addr (PC) to stack
                    self.stack_push16(mem, self.regs.pc);
                    // set PC to operand
                    self.regs.pc = addr;
                    self.ensure_mcycles(6, mem);
                } else {
                    // increment PC over operand
                    self.regs.pc = self.regs.pc.wrapping_add(2);
                    self.ensure_mcycles(3, mem);
                }
            }
            // RET
            0xC9 => {
                // get operand
                let addr = self.stack_pop16(mem);
                // set PC to operand
                self.regs.pc = addr;
                self.ensure_mcycles(4, mem);
            }
            // RET cond
            0xC0 | 0xC8 | 0xD0 | 0xD8 => {
                // get condition bits
                let cond_bits = (opcode >> 3) & 0x03;

                if self.check_jmp_condition(cond_bits) {
                    // get operand
                    let addr = self.stack_pop16(mem);
                    // set PC to operand
                    self.regs.pc = addr;
                    self.ensure_mcycles(5, mem);
                } else {
                    self.ensure_mcycles(2, mem);
                }
            }
            // RETI
            0xD9 => {
                // enable interrupts
                self.ime = true;
                // get operand
                let addr = self.stack_pop16(mem);
                // set PC to operand
                self.regs.pc = addr;
                self.ensure_mcycles(4, mem);
            }
            // RST vec
            0xC0..=0xFF if (opcode & 0x07) == 0x07 => {
                // get target bits
                let target_bits = (opcode >> 3) & 0x07;
                // get target address
                let target_addr = (target_bits as u16) * 8; // 00, 08, 10, 18, 20, 28, 30, 38
                // push return addr (PC) to stack
                self.stack_push16(mem, self.regs.pc);
                // set PC to operand
                self.regs.pc = target_addr;
                self.ensure_mcycles(4, mem);
            }

            // 8-bit arithmetic instructions
            // ADD a r8
            0x80..=0x87 => {
                // get reg val
                let reg_bits = opcode & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // perform addition
                let (res, zero, hcarry, carry) = self.add_with_flags(self.regs.a, val, 0);
                // set result + flags
                self.regs.a = res;
                self.regs.set_flags(zero, false, hcarry, carry);
            }
            // ADD a u8
            0xC6 => {
                // get operand
                let val = self.fetch(mem);
                // perform addition
                let (res, zero, hcarry, carry) = self.add_with_flags(self.regs.a, val, 0);
                // set result + flags
                self.regs.a = res;
                self.regs.set_flags(zero, false, hcarry, carry);
            }
            // ADC a r8
            0x88..=0x8F => {
                // get reg val
                let reg_bits = opcode & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // perform addition
                let (res, zero, hcarry, carry) =
                    self.add_with_flags(self.regs.a, val, self.regs.f_carry() as u8);
                // set (result + previous carry) + flags
                self.regs.a = res;
                self.regs.set_flags(zero, false, hcarry, carry);
            }
            // ADC a u8
            0xCE => {
                // get operand
                let val = self.fetch(mem);
                // perform addition
                let (res, zero, hcarry, carry) =
                    self.add_with_flags(self.regs.a, val, self.regs.f_carry() as u8);
                // set result + flags
                self.regs.a = res;
                self.regs.set_flags(zero, false, hcarry, carry);
            }
            // SUB a r8
            0x90..=0x97 => {
                // get reg val
                let reg_bits = opcode & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // perform subtraction
                let (res, zero, hcarry, carry) = self.sub_with_flags(self.regs.a, val, 0);
                // set result + flags
                self.regs.a = res;
                self.regs.set_flags(zero, true, hcarry, carry);
            }
            // SUB a u8
            0xD6 => {
                // get operand
                let val = self.fetch(mem);
                // perform subtraction
                let (res, zero, hcarry, carry) = self.sub_with_flags(self.regs.a, val, 0);
                // set result + flags
                self.regs.a = res;
                self.regs.set_flags(zero, true, hcarry, carry);
            }
            // SBC a r8
            0x98..=0x9f => {
                // get reg val
                let reg_bits = opcode & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // perform subtraction
                let (res, zero, hcarry, carry) =
                    self.sub_with_flags(self.regs.a, val, self.regs.f_carry() as u8);
                // set result + flags
                self.regs.a = res;
                self.regs.set_flags(zero, true, hcarry, carry);
            }
            // SBC a u8
            0xDE => {
                // get operand
                let val = self.fetch(mem);
                // perform subtraction
                let (res, zero, hcarry, carry) =
                    self.sub_with_flags(self.regs.a, val, self.regs.f_carry() as u8);
                // set result + flags
                self.regs.a = res;
                self.regs.set_flags(zero, true, hcarry, carry);
            }
            // INC r8
            0x00..=0x3F if (opcode & 0x07) == 0x04 => {
                // get reg val
                let reg_bits = (opcode >> 3) & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // perform increment
                let (res, zero, hcarry, _) = self.add_with_flags(val, 1, 0);
                // set result + flags
                self.write_reg_bits(mem, reg_bits, res);
                self.regs
                    .set_flags(zero, false, hcarry, self.regs.f_carry());
            }
            // DEC r8
            0x00..=0x3F if (opcode & 0x07) == 0x05 => {
                // get reg val
                let reg_bits = (opcode >> 3) & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // perform increment
                let (res, zero, hcarry, _) = self.sub_with_flags(val, 1, 0);
                // set result + flags
                self.write_reg_bits(mem, reg_bits, res);
                self.regs.set_flags(zero, true, hcarry, self.regs.f_carry());
            }
            // CP a r8
            0xB8..=0xBF => {
                // get reg val
                let reg_bits = opcode & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // perform subtraction
                let (_, zero, hcarry, carry) = self.sub_with_flags(self.regs.a, val, 0);
                // set result + flags
                self.regs.set_flags(zero, true, hcarry, carry);
            }
            // CP a u8
            0xFE => {
                // get operand
                let val = self.fetch(mem);
                // perform subtraction
                let (_, zero, hcarry, carry) = self.sub_with_flags(self.regs.a, val, 0);
                // set flags
                self.regs.set_flags(zero, true, hcarry, carry);
            }
            // DAA
            0x27 => {
                // ref: https://rgbds.gbdev.io/docs/master/gbz80.7#DAA
                let mut adj: u8 = 0;
                if self.regs.f_sub() {
                    if self.regs.f_hcarry() {
                        adj += 0x6;
                    }
                    if self.regs.f_carry() {
                        adj += 0x60;
                    }
                    self.regs.a = self.regs.a.wrapping_sub(adj);
                } else {
                    if self.regs.f_hcarry() || self.regs.a & 0xF > 0x9 {
                        adj += 0x6;
                    }
                    if self.regs.f_carry() || self.regs.a > 0x99 {
                        adj += 0x60;
                        self.regs.set_f_carry(true);
                    }
                    self.regs.a = self.regs.a.wrapping_add(adj);
                }
                self.regs.set_f_zero(self.regs.a == 0);
                self.regs.set_f_hcarry(false);
            }
            // CPL
            0x2F => {
                // complement a
                self.regs.a = !self.regs.a;
                // set flags
                self.regs.set_f_sub(true);
                self.regs.set_f_hcarry(true);
            }

            // 16-bit arithmetic instructions
            // ADD hl r16
            0x09 | 0x19 | 0x29 | 0x39 => {
                // get reg vall
                let reg_bits = (opcode >> 4) & 0x03;
                let val = self.read_reg16_bits(reg_bits);
                // perform addition
                let (res, _, hcarry, carry) = self.add16_with_flags(self.regs.hl(), val, 0);
                // set result + flags
                self.regs.set_hl(res);
                self.regs
                    .set_flags(self.regs.f_zero(), false, hcarry, carry);
                self.ensure_mcycles(2, mem);
            }
            // INC r16
            0x03 | 0x13 | 0x23 | 0x33 => {
                // get reg vall
                let reg_bits = (opcode >> 4) & 0x03;
                let val = self.read_reg16_bits(reg_bits);
                // set result
                self.write_reg16_bits(reg_bits, val.wrapping_add(1));
                self.ensure_mcycles(2, mem);
            }
            // DEC r16
            0x0B | 0x1B | 0x2B | 0x3B => {
                // get reg vall
                let reg_bits = (opcode >> 4) & 0x03;
                let val = self.read_reg16_bits(reg_bits);
                // set result
                self.write_reg16_bits(reg_bits, val.wrapping_sub(1));
                self.ensure_mcycles(2, mem);
            }

            // logical instructions
            // AND a r8
            0xA0..=0xA7 => {
                // get reg val
                let reg_bits = opcode & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // set result + flags
                self.regs.a = self.regs.a & val;
                self.regs.set_flags(self.regs.a == 0, false, true, false);
            }
            // AND a u8
            0xE6 => {
                // get operand
                let val = self.fetch(mem);
                // set result + flags
                self.regs.a = self.regs.a & val;
                self.regs.set_flags(self.regs.a == 0, false, true, false);
            }
            // OR a r8
            0xB0..=0xB7 => {
                // get reg val
                let reg_bits = opcode & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // set result + flags
                self.regs.a = self.regs.a | val;
                self.regs.set_flags(self.regs.a == 0, false, false, false);
            }
            // OR a u8
            0xF6 => {
                // get operand
                let val = self.fetch(mem);
                // set result + flags
                self.regs.a = self.regs.a | val;
                self.regs.set_flags(self.regs.a == 0, false, false, false);
            }
            // XOR a r8
            0xA8..=0xAF => {
                // get reg val
                let reg_bits = opcode & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // set result + flags
                self.regs.a = self.regs.a ^ val;
                self.regs.set_flags(self.regs.a == 0, false, false, false);
            }
            // XOR a u8
            0xEE => {
                // get operand
                let val = self.fetch(mem);
                // set result + flags
                self.regs.a = self.regs.a ^ val;
                self.regs.set_flags(self.regs.a == 0, false, false, false);
            }

            // stack instructions
            // LD (u16) sp
            0x08 => {
                // get operand
                let addr = self.fetch16(mem);
                // write value of a to addr
                self.write_cycle(mem, addr, self.regs.sp as u8);
                self.write_cycle(mem, addr + 1, (self.regs.sp >> 8) as u8);
            }
            // LD sp hl
            0xF9 => {
                // set hl to sp
                self.regs.sp = self.regs.hl();
                self.ensure_mcycles(2, mem);
            }
            // PUSH r16
            0xC5 | 0xD5 | 0xE5 => {
                // get reg val
                let reg_bits = (opcode >> 4) & 0x03;
                let val = self.read_reg16_bits(reg_bits);
                // push val to stack
                self.stack_push16(mem, val);
                self.ensure_mcycles(4, mem);
            }
            // PUSH af
            0xF5 => {
                // push val to stack
                self.stack_push16(mem, self.regs.af());
                self.ensure_mcycles(4, mem);
            }
            // POP r16
            0xC1 | 0xD1 | 0xE1 => {
                // pop val from stack
                let val = self.stack_pop16(mem);
                // write val to reg
                let reg_bits = (opcode >> 4) & 0x03;
                self.write_reg16_bits(reg_bits, val);
                self.ensure_mcycles(3, mem);
            }
            // POP af
            0xF1 => {
                // pop val from stack
                let val = self.stack_pop16(mem);
                // set af to val
                self.regs.set_af(val);
                self.ensure_mcycles(3, mem);
            }
            // ADD sp i8
            0xE8 => {
                // get operand
                let offset = self.fetch(mem);
                // perform op
                self.regs.sp = self.stack_add_signed(offset as i8);
                self.ensure_mcycles(4, mem);
            }
            // LD hl sp+i8
            0xF8 => {
                // get operand
                let offset = self.fetch(mem);
                // perform op
                let res = self.stack_add_signed(offset as i8);
                // set hl to sp
                self.regs.set_hl(res);
                self.ensure_mcycles(3, mem);
            }

            // carry flag instructions
            // SCF
            0x37 => {
                self.regs.set_flags(self.regs.f_zero(), false, false, true);
            }
            // CCF
            0x3F => {
                self.regs
                    .set_flags(self.regs.f_zero(), false, false, !self.regs.f_carry());
            }

            // arithmetic shifts & rotates
            // RLA
            0x17 => {
                // get acc value
                let val = self.regs.a;
                // set result + flags
                let res = val << 1;
                self.regs.a = (res & !0x01) | (self.regs.f_carry() as u8); // set carry to LSB
                self.regs.set_flags(false, false, false, (val & 0x80) != 0); // set val MSB to carry
            }
            // RRA
            0x1F => {
                // get acc value
                let val = self.regs.a;
                // set result + flags
                let res = val >> 1;
                self.regs.a = (res & !(1 << 7)) | ((self.regs.f_carry() as u8) << 7); // set carry to MSB
                self.regs.set_flags(false, false, false, (val & 0x01) != 0); // set val LSB to carry
            }
            // RLCA
            0x07 => {
                // get acc value
                let val = self.regs.a;
                self.regs.a = val.rotate_left(1);
                self.regs.set_flags(false, false, false, (val & 0x80) != 0); // set val MSB to carry
            }
            // RRCA
            0x0F => {
                // get acc value
                let val = self.regs.a;
                self.regs.a = val.rotate_right(1);
                self.regs.set_flags(false, false, false, (val & 0x01) != 0); // set val LSB to carry
            }

            // prefix instructions
            // PREFIX CB
            0xCB => {
                // get operand & exec
                let prefix_opcode = self.fetch(mem);
                return self.exec_prefix(prefix_opcode, mem);
            }

            _ => return Err(QBoyErr::UnimplementedOpcode(opcode)),
        };

        return Ok(());
    }

    /// check JP/JR instruction condition
    fn check_jmp_condition(&self, bits: u8) -> bool {
        match bits & 0x03 {
            0 => !self.regs.f_zero(),
            1 => self.regs.f_zero(),
            2 => !self.regs.f_carry(),
            3 => self.regs.f_carry(),
            _ => unreachable!(),
        }
    }
}
