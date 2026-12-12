use crate::cpu::Cpu;

impl Cpu {
    /// add the two values and return the result along with flags
    /// as (reults, zero, hcarry, carry)
    pub(super) fn add_with_flags(&self, a: u8, b: u8, c: u8) -> (u8, bool, bool, bool) {
        // widen vals
        let a_16 = a as u16;
        let b_16 = b as u16;
        let c_16 = c as u16;

        // calculate res
        let res_16 = a_16 + b_16 + c_16;
        let res_8 = res_16 as u8;

        // calculate flags
        let zero = res_8 == 0;
        let hcarry = ((a & 0x0F) + (b & 0x0F) + c) > 0x0F; // check if lower nibbles overflow
        let carry = res_16 > 0xFF;

        (res_8, zero, hcarry, carry)
    }

    /// subs the two values and return the result along with flags
    /// as (reults, zero, hcarry, carry)
    pub(super) fn sub_with_flags(&self, a: u8, b: u8, c: u8) -> (u8, bool, bool, bool) {
        // widen vals to signed
        let a_16s = a as i16;
        let b_16s = b as i16;
        let c_16s = c as i16;

        // calculate res
        let res_16 = a_16s - b_16s - c_16s;
        let res_8 = res_16 as u8;

        // calculate flags
        let zero = res_8 == 0;
        let hcarry = (a_16s & 0x0F) - (b_16s & 0x0F) - c_16s < 0; // check if lower nibbles overflow
        let carry = res_16 < 0;

        (res_8, zero, hcarry, carry)
    }

    /// add the two 16-bit values and return the result along with flags
    /// as (reults, zero, hcarry, carry)
    pub(super) fn add16_with_flags(&self, a: u16, b: u16, c: u16) -> (u16, bool, bool, bool) {
        // widen vals
        let a_32 = a as u32;
        let b_32 = b as u32;
        let c_32 = c as u32;

        // calculate res
        let res_32 = a_32 + b_32 + c_32;
        let res_16 = res_32 as u16;

        // calculate flags
        let zero = res_16 == 0;
        let hcarry = ((a_32 & 0x0FFF) + (b_32 & 0x0FFF) + c_32) > 0x0FFF; // check overflow from bit 11 to 12
        let carry = res_32 > 0xFFFF;

        (res_16, zero, hcarry, carry)
    }
}
