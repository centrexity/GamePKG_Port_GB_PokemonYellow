// Top-level static bank dispatcher for Pokemon Yellow.
// Zero opcode fetch/decode at runtime.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc < 0x4000 {
        crate::recomp::bank_00::dispatch(g);
    } else if v_pc < 0x8000 {
        match g.effective_rom_bank() {
            0x00 => crate::recomp::bank_00::dispatch(g),
            0x01 => crate::recomp::bank_01::dispatch(g),
            0x02 => crate::recomp::bank_02::dispatch(g),
            0x03 => crate::recomp::bank_03::dispatch(g),
            0x04 => crate::recomp::bank_04::dispatch(g),
            0x05 => crate::recomp::bank_05::dispatch(g),
            0x06 => crate::recomp::bank_06::dispatch(g),
            0x07 => crate::recomp::bank_07::dispatch(g),
            0x08 => crate::recomp::bank_08::dispatch(g),
            0x09 => crate::recomp::bank_09::dispatch(g),
            0x0A => crate::recomp::bank_0a::dispatch(g),
            0x0B => crate::recomp::bank_0b::dispatch(g),
            0x0C => crate::recomp::bank_0c::dispatch(g),
            0x0D => crate::recomp::bank_0d::dispatch(g),
            0x0E => crate::recomp::bank_0e::dispatch(g),
            0x0F => crate::recomp::bank_0f::dispatch(g),
            0x10 => crate::recomp::bank_10::dispatch(g),
            0x11 => crate::recomp::bank_11::dispatch(g),
            0x12 => crate::recomp::bank_12::dispatch(g),
            0x13 => crate::recomp::bank_13::dispatch(g),
            0x14 => crate::recomp::bank_14::dispatch(g),
            0x15 => crate::recomp::bank_15::dispatch(g),
            0x16 => crate::recomp::bank_16::dispatch(g),
            0x17 => crate::recomp::bank_17::dispatch(g),
            0x18 => crate::recomp::bank_18::dispatch(g),
            0x1C => crate::recomp::bank_1c::dispatch(g),
            0x1D => crate::recomp::bank_1d::dispatch(g),
            0x1E => crate::recomp::bank_1e::dispatch(g),
            0x1F => crate::recomp::bank_1f::dispatch(g),
            0x20 => crate::recomp::bank_20::dispatch(g),
            0x2F => crate::recomp::bank_2f::dispatch(g),
            0x3A => crate::recomp::bank_3a::dispatch(g),
            0x3C => crate::recomp::bank_3c::dispatch(g),
            0x3D => crate::recomp::bank_3d::dispatch(g),
            0x3E => crate::recomp::bank_3e::dispatch(g),
            0x3F => crate::recomp::bank_3f::dispatch(g),
            _ => g.on_uncompiled(),
        }
    } else {
        crate::recomp::ram_code::dispatch_ram(g);
    }
}
