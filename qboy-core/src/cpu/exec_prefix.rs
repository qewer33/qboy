use crate::{
    bus::Bus,
    cpu::Cpu,
    qboy::{QBoyErr, QBoyResult},
};

impl Cpu {
    /// decode & execute prefix instructions, called inside `exec()`
    pub(super) fn exec_prefix(&mut self, opcode: u8, mem: &mut Bus) -> QBoyResult<()> {
        match opcode {
            // RLC r8
            0x00..=0x07 => {
                // get reg value
                let reg_bits = opcode & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // set result + flags
                let res = val.rotate_left(1);
                self.write_reg_bits(mem, reg_bits, res);
                self.regs
                    .set_flags(res == 0, false, false, (val & 0x80) != 0); // set val MSB to carry
            }
            // RRC r8
            0x08..=0x0F => {
                // get reg value
                let reg_bits = opcode & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // set result + flags
                let res = val.rotate_right(1);
                self.write_reg_bits(mem, reg_bits, res);
                self.regs
                    .set_flags(res == 0, false, false, (val & 0x01) != 0); // set val LSB to carry
            }

            // SLA r8
            0x20..=0x27 => {
                // get reg value
                let reg_bits = opcode & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // set result + flags
                let res = val << 1;
                self.write_reg_bits(mem, reg_bits, res);
                self.regs
                    .set_flags(res == 0, false, false, (val & 0x80) != 0); // set val MSB to carry
            }
            // SRA r8
            0x28..=0x2F => {
                // get reg value
                let reg_bits = opcode & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // set result + flags
                let res = (val as i8 >> 1) as u8; // arithmetic (signed) shift
                self.write_reg_bits(mem, reg_bits, res);
                self.regs
                    .set_flags(res == 0, false, false, (val & 0x01) == 1);
            }

            // RL r8
            0x10..=0x17 => {
                // get reg value
                let reg_bits = opcode & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // set result + flags
                let mut res = val << 1;
                res = (res & !0x01) | (self.regs.f_carry() as u8); // set carry to LSB
                self.write_reg_bits(mem, reg_bits, res);
                self.regs
                    .set_flags(res == 0, false, false, (val & 0x80) != 0);
            }
            // RR r8
            0x18..=0x1F => {
                // get reg value
                let reg_bits = opcode & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // set result + flags
                let mut res = val >> 1;
                res = (res & !(1 << 7)) | ((self.regs.f_carry() as u8) << 7); // set carry to MSB
                self.write_reg_bits(mem, reg_bits, res);
                self.regs
                    .set_flags(res == 0, false, false, (val & 0x01) != 0);
            }

            // SRL r8
            0x38..=0x3F => {
                // get reg value
                let reg_bits = opcode & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // set result + flags
                let res = val >> 1;
                self.write_reg_bits(mem, reg_bits, res);
                self.regs
                    .set_flags(res == 0, false, false, (val & 0x01) == 1);
            }

            // SWAP r8
            0x30..=0x37 => {
                // get reg value
                let reg_bits = opcode & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // set result + flags
                let res = (val & 0x0F) << 4 | (val & 0xF0) >> 4;
                self.write_reg_bits(mem, reg_bits, res);
                self.regs.set_flags(res == 0, false, false, false);
            }

            // BIT u3 r8
            0x40..=0x7F => {
                // get reg value
                let reg_bits = opcode & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // get bit num
                let num = (opcode & 0x38) >> 3;
                // set fags
                self.regs.set_f_zero((val >> num) & 0x01 == 0);
                self.regs.set_f_sub(false);
                self.regs.set_f_hcarry(true);
            }

            // RES u3 r8
            0x80..=0xBF => {
                // get reg value
                let reg_bits = opcode & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // get bit num
                let num = (opcode & 0x38) >> 3;
                // set result
                let res = val & !(1 << num);
                self.write_reg_bits(mem, reg_bits, res);
            }

            // SET u3 r8
            0xC0..=0xFF => {
                // get reg value
                let reg_bits = opcode & 0x07;
                let val = self.read_reg_bits(mem, reg_bits);
                // get bit num
                let num = (opcode & 0x38) >> 3;
                // set result
                let res = val | (1 << num);
                self.write_reg_bits(mem, reg_bits, res);
            }

            _ => return Err(QBoyErr::UnimplementedPrefixOpcode(opcode)),
        };

        Ok(())
    }
}
