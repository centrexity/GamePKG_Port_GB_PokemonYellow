// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x07 (part 2).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_07_5984(g: &mut Gb) {
    loop {
        match g.pc {
            0x5984 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD635, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x598A => {
                g.tick(12); g.set_hl(0xD727);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16);
                g.pc = 0x2817;
                return;
            }
            0x599B => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x59A0;
                if g.should_yield() { return; }
                continue;
            }
            0x59A0 => {
                g.tick(16); g.push16(0x59A3); g.pc = 0x3DDB; return;
            }
            0x59A3 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xD635, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59AB => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x80;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC206, g.a);
                g.tick(12); g.write8(0xCD3B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A0A => {
                g.tick(16); g.push16(0x5A0D); g.pc = 0x3C29; return;
            }
            0x5A0D => {
                g.tick(12); g.a = g.read8(0xD662);
                g.tick(12); g.set_hl(0x5A17);
                g.tick(16); g.push16(0x5A16); g.pc = 0x3D93; return;
            }
            0x5A16 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A1B => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x20;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC206, g.a);
                g.tick(12); g.write8(0xCD3B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A32 => {
                g.tick(12); g.a = g.read8(0xD727);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5A38;
                if g.should_yield() { return; }
                continue;
            }
            0x5A38 => {
                g.tick(12); g.set_hl(0x5A71);
                g.tick(16); g.push16(0x5A3E); g.pc = 0x34BC; return;
            }
            0x5A3E => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5A3F;
                if g.should_yield() { return; }
                continue;
            }
            0x5A3F => {
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.b = 0x16;
                g.tick(12); g.set_hl(0x653A);
                g.tick(16); g.push16(0x5A4F); g.pc = 0x3E84; return;
            }
            0x5A4F => {
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A64;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5A54;
                if g.should_yield() { return; }
                continue;
            }
            0x5A54 => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x5A5B); g.pc = 0x2817; return;
            }
            0x5A5B => {
                g.tick(16); g.push16(0x5A5E); g.pc = 0x5A1B; return;
            }
            0x5A5E => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD662, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A64 => {
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x5A6B); g.pc = 0x2817; return;
            }
            0x5A6B => {
                g.tick(12); g.set_hl(0xD727);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A76 => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5A7B;
                if g.should_yield() { return; }
                continue;
            }
            0x5A7B => {
                g.tick(16); g.push16(0x5A7E); g.pc = 0x3DDB; return;
            }
            0x5A7E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xD662, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5AD1 => {
                g.tick(16); g.push16(0x5AD4); g.pc = 0x3C29; return;
            }
            0x5AD4 => {
                g.tick(12); g.set_hl(0x5ADD);
                g.tick(12); g.a = g.read8(0xD636);
                g.tick(16);
                g.pc = 0x3D93;
                return;
            }
            0x5AE1 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x10;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC206, g.a);
                g.tick(12); g.write8(0xCD3B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5AF8 => {
                g.tick(12); g.a = g.read8(0xD727);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5AFE;
                if g.should_yield() { return; }
                continue;
            }
            0x5AFE => {
                g.tick(12); g.set_hl(0x5B36);
                g.tick(16); g.push16(0x5B04); g.pc = 0x34BC; return;
            }
            0x5B04 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5B05;
                if g.should_yield() { return; }
                continue;
            }
            0x5B05 => {
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.b = 0x16;
                g.tick(12); g.set_hl(0x653A);
                g.tick(16); g.push16(0x5B15); g.pc = 0x3E84; return;
            }
            0x5B15 => {
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B2A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B1A;
                if g.should_yield() { return; }
                continue;
            }
            0x5B1A => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x5B21); g.pc = 0x2817; return;
            }
            0x5B21 => {
                g.tick(16); g.push16(0x5B24); g.pc = 0x5AE1; return;
            }
            0x5B24 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD636, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B2A => {
                g.tick(12); g.set_hl(0xD727);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16);
                g.pc = 0x2817;
                return;
            }
            0x5B3B => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5B40;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_07_5b40(g: &mut Gb) {
    loop {
        match g.pc {
            0x5B40 => {
                g.tick(16); g.push16(0x5B43); g.pc = 0x3DDB; return;
            }
            0x5B43 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xD636, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B93 => {
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xD364, g.a);
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x5BD0 => {
                g.tick(16); g.push16(0x5BD3); g.pc = 0x3C29; return;
            }
            0x5BD3 => {
                g.tick(12); g.set_hl(0x5C05);
                g.tick(12); g.set_de(0x5BE3);
                g.tick(12); g.a = g.read8(0xD662);
                g.tick(16); g.push16(0x5BDF); g.pc = 0x30FC; return;
            }
            0x5BDF => {
                g.tick(12); g.write8(0xD662, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5C72 => {
                g.tick(16); g.push16(0x5C75); g.pc = 0x3168; return;
            }
            0x5C75 => {
                g.tick(12); g.a = g.read8(0xDA38);
                g.tick(12); g.write8(0xD662, g.a);
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5C7F => {
                g.tick(12); g.set_hl(0x5C05);
                g.tick(12);
                g.pc = 0x5C72;
                if g.should_yield() { return; }
                continue;
            }
            0x5C85 => {
                g.tick(12); g.set_hl(0x5C11);
                g.tick(12);
                g.pc = 0x5C72;
                if g.should_yield() { return; }
                continue;
            }
            0x5C8B => {
                g.tick(12); g.set_hl(0x5C1D);
                g.tick(12);
                g.pc = 0x5C72;
                if g.should_yield() { return; }
                continue;
            }
            0x5C91 => {
                g.tick(12); g.set_hl(0x5C29);
                g.tick(12);
                g.pc = 0x5C72;
                if g.should_yield() { return; }
                continue;
            }
            0x5C97 => {
                g.tick(12); g.set_hl(0x5C35);
                g.tick(12);
                g.pc = 0x5C72;
                if g.should_yield() { return; }
                continue;
            }
            0x5C9D => {
                g.tick(12); g.set_hl(0x5C41);
                g.tick(12);
                g.pc = 0x5C72;
                if g.should_yield() { return; }
                continue;
            }
            0x5CA3 => {
                g.tick(12); g.set_hl(0x5C4D);
                g.tick(12);
                g.pc = 0x5C72;
                if g.should_yield() { return; }
                continue;
            }
            0x5CA9 => {
                g.tick(12); g.set_hl(0x5C59);
                g.tick(12);
                g.pc = 0x5C72;
                if g.should_yield() { return; }
                continue;
            }
            0x5CAF => {
                g.tick(12); g.set_hl(0x5C65);
                g.tick(12);
                g.pc = 0x5C72;
                if g.should_yield() { return; }
                continue;
            }
            0x5EC4 => {
                g.tick(16); g.push16(0x5EC7); g.pc = 0x3C29; return;
            }
            0x5EC7 => {
                g.tick(8); g.a = 0x16;
                g.tick(12); g.write8(0xD364, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F02 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x5F0A => {
                g.tick(12); g.a = g.read8(0xD7DF);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                g.tick(12); g.set_hl(0x5F40);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5F2F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F14;
                if g.should_yield() { return; }
                continue;
            }
            0x5F14 => {
                g.tick(12); g.set_hl(0x5F35);
                g.tick(16); g.push16(0x5F1A); g.pc = 0x3C36; return;
            }
            0x5F1A => {
                g.tick(12); g.set_bc(0xC501);
                g.tick(16); g.push16(0x5F20); g.pc = 0x3E3F; return;
            }
            0x5F20 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5F2C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F22;
                if g.should_yield() { return; }
                continue;
            }
            0x5F22 => {
                g.tick(12); g.set_hl(0xD7DF);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5F3A);
                g.tick(12);
                g.pc = 0x5F2F;
                if g.should_yield() { return; }
                continue;
            }
            0x5F2C => {
                g.tick(12); g.set_hl(0x5F45);
                g.pc = 0x5F2F;
                if g.should_yield() { return; }
            }
            0x5F2F => {
                g.tick(16); g.push16(0x5F32); g.pc = 0x3C36; return;
            }
            0x5F32 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5F4B => {
                g.tick(12); g.set_hl(0x5F5C);
                g.tick(16); g.push16(0x5F51); g.pc = 0x3C36; return;
            }
            0x5F51 => {
                g.tick(8); g.a = 0x23;
                g.tick(16); g.push16(0x5F56); g.pc = 0x118B; return;
            }
            0x5F56 => {
                g.tick(16); g.push16(0x5F59); g.pc = 0x373E; return;
            }
            0x5F59 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5F8D => {
                g.tick(16); g.push16(0x5F90); g.pc = 0x3C29; return;
            }
            0x5F90 => {
                g.tick(12); g.set_hl(0x5FA8);
                g.tick(12); g.a = g.read8(0xD60D);
                g.tick(16); g.push16(0x5F99); g.pc = 0x3D93; return;
            }
            0x5F99 => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_cp(0x04);
                g.tick(8); g.a = 0x22;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5FA4;
                    return;
                }
                g.tick(8);
                g.pc = 0x5FA2;
                if g.should_yield() { return; }
                continue;
            }
            0x5FA2 => {
                g.tick(8); g.a = 0x21;
                g.pc = 0x5FA4;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_07_5fa4(g: &mut Gb) {
    loop {
        match g.pc {
            0x5FA4 => {
                g.tick(12); g.write8(0xD364, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5FAE => {
                g.tick(12); g.set_hl(0x5FC5);
                g.tick(16); g.push16(0x5FB4); g.pc = 0x34BC; return;
            }
            0x5FB4 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5FB5;
                if g.should_yield() { return; }
                continue;
            }
            0x5FB5 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xC119, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x5FC4); g.pc = 0x2817; return;
            }
            0x5FC4 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5FCA => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(8); g.a = 0x80;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(12); g.write8(0xC109, g.a);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(16);
                g.pc = 0x3415;
                return;
            }
            0x5FDD => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5FE2;
                if g.should_yield() { return; }
                continue;
            }
            0x5FE2 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(16); g.push16(0x5FE9); g.pc = 0x3DDB; return;
            }
            0x5FE9 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD60D, g.a);
                g.pc = 0x5FEE;
                if g.should_yield() { return; }
            }
            0x5FEE => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5FF2 => {
                g.tick(12); g.a = g.read8(0xD355);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6006;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FF9;
                if g.should_yield() { return; }
                continue;
            }
            0x5FF9 => {
                g.tick(12); g.set_hl(0x6014);
                g.tick(16); g.push16(0x5FFF); g.pc = 0x3C36; return;
            }
            0x5FFF => {
                g.tick(16); g.push16(0x6002); g.pc = 0x5FCA; return;
            }
            0x6002 => {
                g.tick(8); g.a = 0x01;
                g.tick(12);
                g.pc = 0x600E;
                if g.should_yield() { return; }
                continue;
            }
            0x6006 => {
                g.tick(12); g.set_hl(0x602A);
                g.tick(16); g.push16(0x600C); g.pc = 0x3C36; return;
            }
            0x600C => {
                g.tick(8); g.a = 0x02;
                g.pc = 0x600E;
                if g.should_yield() { return; }
            }
            0x600E => {
                g.tick(12); g.write8(0xD60D, g.a);
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6019 => {
                g.tick(8); g.a = 0xA5;
                g.tick(16); g.push16(0x601E); g.pc = 0x3736; return;
            }
            0x601E => {
                g.tick(16); g.push16(0x6021); g.pc = 0x373E; return;
            }
            0x6021 => {
                g.tick(12); g.set_hl(0x6025);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x607A => {
                g.tick(16); g.push16(0x607D); g.pc = 0x609E; return;
            }
            0x607D => {
                g.tick(16); g.push16(0x6080); g.pc = 0x3C29; return;
            }
            0x6080 => {
                g.tick(12); g.a = g.read8(0xD660);
                g.tick(12); g.set_hl(0x608A);
                g.tick(16); g.push16(0x6089); g.pc = 0x3D93; return;
            }
            0x6089 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x609E => {
                g.tick(12); g.set_hl(0xD492);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x60A6;
                if g.should_yield() { return; }
                continue;
            }
            0x60A6 => {
                g.tick(12); g.set_hl(0xD7F1);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60AF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60AD;
                if g.should_yield() { return; }
                continue;
            }
            0x60AD => {
                g.tick(12);
                g.pc = 0x60B3;
                if g.should_yield() { return; }
                continue;
            }
            0x60AF => {
                g.tick(8); g.a = 0x00;
                g.tick(12);
                g.pc = 0x60B5;
                if g.should_yield() { return; }
                continue;
            }
            0x60B3 => {
                g.tick(8); g.a = 0x09;
                g.pc = 0x60B5;
                if g.should_yield() { return; }
            }
            0x60B5 => {
                g.tick(12); g.write8(0xD660, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x60B9 => {
                g.tick(12); g.a = g.read8(0xD471);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60D2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60C0;
                if g.should_yield() { return; }
                continue;
            }
            0x60C0 => {
                g.tick(12); g.set_hl(0x4E73);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x60C8); g.pc = 0x3E84; return;
            }
            0x60C8 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x60D2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60CA;
                if g.should_yield() { return; }
                continue;
            }
            0x60CA => {
                g.tick(12); g.set_hl(0x64D5);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x60D2); g.pc = 0x3E84; return;
            }
            0x60D2 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD660, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x60DC => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_07_60dd(g: &mut Gb) {
    loop {
        match g.pc {
            0x60DD => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_de(0x6108);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60FB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60EB;
                if g.should_yield() { return; }
                continue;
            }
            0x60EB => {
                g.tick(16); g.push16(0x60EE); g.pc = 0x154A; return;
            }
            0x60EE => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60F8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60F0;
                if g.should_yield() { return; }
                continue;
            }
            0x60F0 => {
                g.tick(12); g.set_hl(0x650B);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x60F8); g.pc = 0x3E84; return;
            }
            0x60F8 => {
                g.tick(12); g.set_de(0x610C);
                g.pc = 0x60FB;
                if g.should_yield() { return; }
            }
            0x60FB => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x6102); g.pc = 0x363D; return;
            }
            0x6102 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD660, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6112 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6118;
                if g.should_yield() { return; }
                continue;
            }
            0x6118 => {
                g.tick(8); g.a = 0x61;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x6122); g.pc = 0x3EB4; return;
            }
            0x6122 => {
                g.tick(16); g.push16(0x6125); g.pc = 0x154A; return;
            }
            0x6125 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x613E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6127;
                if g.should_yield() { return; }
                continue;
            }
            0x6127 => {
                g.tick(12); g.set_hl(0x614D);
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6133;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6130;
                if g.should_yield() { return; }
                continue;
            }
            0x6130 => {
                g.tick(12); g.set_hl(0x6152);
                g.pc = 0x6133;
                if g.should_yield() { return; }
            }
            0x6133 => {
                g.tick(16); g.push16(0x6136); g.pc = 0x159B; return;
            }
            0x6136 => {
                g.tick(12); g.set_hl(0x4F20);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x613E); g.pc = 0x3E84; return;
            }
            0x613E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.set_hl(0xD7F1);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD660, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x615A => {
                g.tick(12); g.a = g.read8(0xD7F1);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6160;
                if g.should_yield() { return; }
                continue;
            }
            0x6160 => {
                g.tick(8); g.a = 0xFC;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD660, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x616B => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(8); g.a = 0x0C;
                g.tick(8); g.write8(0xFFEB, g.a);
                g.tick(8); g.a = 0x40;
                g.tick(8); g.write8(0xFFEC, g.a);
                g.tick(8); g.a = 0x06;
                g.tick(8); g.write8(0xFFED, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(8); g.write8(0xFFEE, g.a);
                g.tick(16); g.push16(0x6183); g.pc = 0x3295; return;
            }
            0x6183 => {
                g.tick(8); g.a = 0x62;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x618D); g.pc = 0x3EB4; return;
            }
            0x618D => {
                g.tick(8); g.c = 0x08;
                g.tick(16); g.push16(0x6192); g.pc = 0x372F; return;
            }
            0x6192 => {
                g.tick(12); g.set_hl(0xD471);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x61C6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6199;
                if g.should_yield() { return; }
                continue;
            }
            0x6199 => {
                g.tick(16); g.push16(0x619C); g.pc = 0x154A; return;
            }
            0x619C => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x61C6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x619E;
                if g.should_yield() { return; }
                continue;
            }
            0x619E => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x61A9); g.pc = 0x3488; return;
            }
            0x61A9 => {
                g.tick(12); g.set_hl(0x61DC);
                g.tick(16); g.push16(0x61AF); g.pc = 0x159B; return;
            }
            0x61AF => {
                g.tick(8); g.a = 0x0F;
                g.tick(12); g.write8(0xCD4F, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xCD50, g.a);
                g.tick(8); g.a = 0x4C;
                g.tick(16); g.push16(0x61BE); g.pc = 0x3EB4; return;
            }
            0x61BE => {
                g.tick(12); g.set_hl(0x4F20);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x61C6); g.pc = 0x3E84; return;
            }
            0x61C6 => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(12); g.set_de(0x61D6);
                g.tick(16); g.push16(0x61D0); g.pc = 0x363D; return;
            }
            0x61D0 => {
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xD660, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x61DF => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x61E5;
                if g.should_yield() { return; }
                continue;
            }
            0x61E5 => {
                g.tick(12); g.set_hl(0xD7F1);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD7F0);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x07;
                g.tick(12); g.write8(0xD660, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x61F5 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xC109, g.a);
                g.tick(8); g.a = 0xFC;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.set_de(0x6219);
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(16); g.push16(0x620C); g.pc = 0x3509; return;
            }
            0x620C => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(16); g.push16(0x6213); g.pc = 0x3415; return;
            }
            0x6213 => {
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xD660, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x621C => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6221;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_07_6221(g: &mut Gb) {
    loop {
        match g.pc {
            0x6221 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xC109, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x6235); g.pc = 0x3488; return;
            }
            0x6235 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x6240); g.pc = 0x2817; return;
            }
            0x6240 => {
                g.tick(8); g.a = 0x09;
                g.tick(12); g.write8(0xD660, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6246 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6255 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x6418);
                g.tick(16); g.push16(0x625D); g.pc = 0x3E84; return;
            }
            0x625D => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6261 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x644A);
                g.tick(16); g.push16(0x6269); g.pc = 0x3E84; return;
            }
            0x6269 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x626D => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x64A2);
                g.tick(16); g.push16(0x6275); g.pc = 0x3E84; return;
            }
            0x6275 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x62E4 => {
                g.tick(16); g.push16(0x62E7); g.pc = 0x3C29; return;
            }
            0x62E7 => {
                g.tick(8); g.a = 0x3B;
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x62F1 => {
                g.tick(16); g.push16(0x62F4); g.pc = 0x3C29; return;
            }
            0x62F4 => {
                g.tick(8); g.a = 0x05;
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x62FE => {
                g.tick(16); g.push16(0x6301); g.pc = 0x3C29; return;
            }
            0x6301 => {
                g.tick(12); g.set_hl(0xD2F6);
                g.tick(8); g.b = 0x13;
                g.tick(16); g.push16(0x6309); g.pc = 0x2A81; return;
            }
            0x6309 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.alu_cp(0x02);
                g.tick(8); g.a = 0x06;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6314;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6312;
                if g.should_yield() { return; }
                continue;
            }
            0x6312 => {
                g.tick(8); g.a = 0x07;
                g.pc = 0x6314;
                if g.should_yield() { return; }
            }
            0x6314 => {
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x6321 => {
                g.tick(12); g.set_hl(0xD78F);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6344;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6328;
                if g.should_yield() { return; }
                continue;
            }
            0x6328 => {
                g.tick(12); g.a = g.read8(0xDA46);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6349;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x632E;
                if g.should_yield() { return; }
                continue;
            }
            0x632E => {
                g.tick(12);
                g.pc = 0x6344;
                if g.should_yield() { return; }
                continue;
            }
            0x6330 => {
                g.tick(12); g.a = g.read8(0xD70C);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD70D);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6349;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x633B;
                if g.should_yield() { return; }
                continue;
            }
            0x633B => {
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xD70C, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xD70D, g.a);
                g.pc = 0x6344;
                if g.should_yield() { return; }
            }
            0x6344 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xDA45, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6349 => {
                g.tick(16); g.push16(0x634C); g.pc = 0x3C29; return;
            }
            0x634C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFC6, g.a);
                g.tick(16); g.push16(0x6353); g.pc = 0x2233; return;
            }
            0x6353 => {
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0xB9;
                g.tick(16); g.push16(0x635A); g.pc = 0x2211; return;
            }
            0x635A => {
                g.tick(12); g.a = g.read8(0xC02A);
                g.tick(8); g.alu_cp(0xB9);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x635A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6361;
                if g.should_yield() { return; }
                continue;
            }
            0x6361 => {
                g.tick(8); g.a = 0xD3;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x6368); g.pc = 0x2817; return;
            }
            0x6368 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x9C;
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD42E, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD61E, g.a);
                g.tick(12); g.set_hl(0xD78F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xDA45, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6385 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.set_hl(0x638F);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x6390 => {
                g.tick(12); g.a = g.read8(0xDA46);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x639C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6396;
                if g.should_yield() { return; }
                continue;
            }
            0x6396 => {
                g.tick(12); g.set_hl(0x63A5);
                g.tick(16); g.push16(0x639C); g.pc = 0x3C36; return;
            }
            0x639C => {
                g.tick(12); g.set_hl(0x63AA);
                g.tick(16); g.push16(0x63A2); g.pc = 0x3C36; return;
            }
            0x63A2 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_07_63af(g: &mut Gb) {
    loop {
        match g.pc {
            0x63AF => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x63B5;
                if g.should_yield() { return; }
                continue;
            }
            0x63B5 => {
                g.tick(16); g.push16(0x63B8); g.pc = 0x3C29; return;
            }
            0x63B8 => {
                g.tick(8); g.a = 0x33;
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x64B7 => {
                g.tick(12); g.set_hl(0xD79B);
                g.tick(8); g.a = 0x10;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x64BF => {
                g.tick(8); g.a = 0x06;
                g.tick(8); g.write8(0xFFDB, g.a);
                g.pc = 0x64C3;
                if g.should_yield() { return; }
            }
            0x64C3 => {
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0x6503);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD12E, g.a);
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(8); g.write8(0xFFE0, g.a);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x02;
                g.tick(16); g.push16(0x64E2); g.pc = 0x64B7; return;
            }
            0x64E2 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x64EB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x64E6;
                if g.should_yield() { return; }
                continue;
            }
            0x64E6 => {
                g.tick(12); g.a = g.read8(0xD12E);
                g.tick(12);
                g.pc = 0x64ED;
                if g.should_yield() { return; }
                continue;
            }
            0x64EB => {
                g.tick(8); g.a = 0x0E;
                g.pc = 0x64ED;
                if g.should_yield() { return; }
            }
            0x64ED => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(16); g.push16(0x64F4); g.pc = 0x651B; return;
            }
            0x64F4 => {
                g.tick(12); g.set_hl(0xFFDB);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x64C3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x64FA;
                if g.should_yield() { return; }
                continue;
            }
            0x64FA => {
                g.tick(12); g.set_hl(0x6D59);
                g.tick(8); g.b = 0x03;
                g.tick(16); g.push16(0x6502); g.pc = 0x3E84; return;
            }
            0x6502 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x651B => {
                g.tick(12); g.set_hl(0xC6E8);
                g.tick(12); g.a = g.read8(0xD368);
                g.tick(8); g.alu_add(0x06);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.e = 0x03;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6535;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6531;
                if g.should_yield() { return; }
                continue;
            }
            0x6531 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6531;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6535;
                if g.should_yield() { return; }
                continue;
            }
            0x6535 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xD09E);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x653B => {
                g.tick(16); g.push16(0x653E); g.pc = 0x3C29; return;
            }
            0x653E => {
                g.tick(8); g.a = 0x32;
                g.tick(16); g.push16(0x6543); g.pc = 0x3F3A; return;
            }
            0x6543 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6549 => {
                g.tick(16); g.push16(0x654C); g.pc = 0x3C29; return;
            }
            0x654C => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6552;
                if g.should_yield() { return; }
                continue;
            }
            0x6552 => {
                g.tick(12); g.a = g.read8(0xD7F1);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65AD;
                    return;
                }
                g.tick(8);
                g.pc = 0x6559;
                if g.should_yield() { return; }
                continue;
            }
            0x6559 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6561;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x655D;
                if g.should_yield() { return; }
                continue;
            }
            0x655D => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6566;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6561;
                if g.should_yield() { return; }
                continue;
            }
            0x6561 => {
                g.tick(8); g.a = 0x2F;
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x6566 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(8); g.a = 0x30;
                g.tick(16); g.push16(0x6570); g.pc = 0x3F3A; return;
            }
            0x6570 => {
                g.tick(8); g.c = 0x20;
                g.tick(16); g.push16(0x6575); g.pc = 0x372F; return;
            }
            0x6575 => {
                g.tick(8); g.a = 0x8C;
                g.tick(16); g.push16(0x657A); g.pc = 0x2238; return;
            }
            0x657A => {
                g.tick(16); g.push16(0x657D); g.pc = 0x373E; return;
            }
            0x657D => {
                g.tick(8); g.c = 0x50;
                g.tick(16); g.push16(0x6582); g.pc = 0x372F; return;
            }
            0x6582 => {
                g.tick(8); g.a = 0x9C;
                g.tick(16); g.push16(0x6587); g.pc = 0x2238; return;
            }
            0x6587 => {
                g.tick(16); g.push16(0x658A); g.pc = 0x373E; return;
            }
            0x658A => {
                g.tick(8); g.c = 0x30;
                g.tick(16); g.push16(0x658F); g.pc = 0x372F; return;
            }
            0x658F => {
                g.tick(8); g.a = 0x8C;
                g.tick(16); g.push16(0x6594); g.pc = 0x2238; return;
            }
            0x6594 => {
                g.tick(16); g.push16(0x6597); g.pc = 0x373E; return;
            }
            0x6597 => {
                g.tick(8); g.c = 0x20;
                g.tick(16); g.push16(0x659C); g.pc = 0x372F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_07_659c(g: &mut Gb) {
    loop {
        match g.pc {
            0x659C => {
                g.tick(8); g.a = 0x86;
                g.tick(16); g.push16(0x65A1); g.pc = 0x2238; return;
            }
            0x65A1 => {
                g.tick(16); g.push16(0x65A4); g.pc = 0x373E; return;
            }
            0x65A4 => {
                g.tick(16); g.push16(0x65A7); g.pc = 0x216B; return;
            }
            0x65A7 => {
                g.tick(12); g.set_hl(0xD7F1);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x65AD => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(8); g.a = 0x31;
                g.tick(16); g.push16(0x65B7); g.pc = 0x3F3A; return;
            }
            0x65B7 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6684 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x668A;
                if g.should_yield() { return; }
                continue;
            }
            0x668A => {
                g.tick(16); g.push16(0x668D); g.pc = 0x3C29; return;
            }
            0x668D => {
                g.tick(8); g.a = 0x08;
                g.tick(16); g.push16(0x6692); g.pc = 0x3F3A; return;
            }
            0x6692 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

