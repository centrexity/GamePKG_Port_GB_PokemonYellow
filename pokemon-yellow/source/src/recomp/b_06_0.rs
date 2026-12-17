// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x06 (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_06_4dfa(g: &mut Gb) {
    loop {
        match g.pc {
            0x4DFA => {
                g.tick(12); g.a = g.read8(0xD74A);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E06;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E01;
                if g.should_yield() { return; }
                continue;
            }
            0x4E01 => {
                g.tick(12); g.set_hl(0xD746);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.pc = 0x4E06;
                if g.should_yield() { return; }
            }
            0x4E06 => {
                g.tick(16); g.push16(0x4E09); g.pc = 0x3C29; return;
            }
            0x4E09 => {
                g.tick(12); g.set_hl(0x4E12);
                g.tick(12); g.a = g.read8(0xD5F0);
                g.tick(16);
                g.pc = 0x3D93;
                return;
            }
            0x4E26 => {
                g.tick(12); g.a = g.read8(0xD746);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4E2C;
                if g.should_yield() { return; }
                continue;
            }
            0x4E2C => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_cp(0x00);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4E32;
                if g.should_yield() { return; }
                continue;
            }
            0x4E32 => {
                g.tick(12); g.set_hl(0xD746);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x0A);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E40;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E3E;
                if g.should_yield() { return; }
                continue;
            }
            0x4E3E => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.pc = 0x4E40;
                if g.should_yield() { return; }
            }
            0x4E40 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(16); g.push16(0x4E50); g.pc = 0x2233; return;
            }
            0x4E50 => {
                g.tick(8); g.a = 0x02;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.a = 0xDB;
                g.tick(16); g.push16(0x4E58); g.pc = 0x2211; return;
            }
            0x4E58 => {
                g.tick(12); g.set_hl(0xD74A);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD5F0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E63 => {
                g.tick(8); g.a = 0xFC;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF0D, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4E73); g.pc = 0x2817; return;
            }
            0x4E73 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.set_hl(0xC214);
                g.tick(8); g.a = 0x08;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x0E;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x4E8B); g.pc = 0x3EB4; return;
            }
            0x4E8B => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xC111, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xC119, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD5F0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E9B => {
                g.tick(16); g.push16(0x4E9E); g.pc = 0x3DDB; return;
            }
            0x4E9E => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD360, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF9B, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF95, g.a);
                g.tick(8); g.a = 0x22;
                g.tick(16); g.push16(0x4EB2); g.pc = 0x3EB4; return;
            }
            0x4EB2 => {
                g.tick(12); g.set_hl(0xFF95);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.a = 0x20;
                g.tick(16); g.push16(0x4EBB); g.pc = 0x3EB4; return;
            }
            0x4EBB => {
                g.tick(12); g.set_de(0xCC97);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4EC5); g.pc = 0x363D; return;
            }
            0x4EC5 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD5F0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4ECB => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4ED1;
                if g.should_yield() { return; }
                continue;
            }
            0x4ED1 => {
                g.tick(8); g.a = 0xFC;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF0D, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xC111, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xC119, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4EEC); g.pc = 0x2817; return;
            }
            0x4EEC => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xC111, g.a);
                g.tick(12); g.a = g.read8(0xD746);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                g.tick(8); g.a = 0x0C;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F01;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EFF;
                if g.should_yield() { return; }
                continue;
            }
            0x4EFF => {
                g.tick(8); g.a = 0x08;
                g.pc = 0x4F01;
                if g.should_yield() { return; }
            }
            0x4F01 => {
                g.tick(12); g.write8(0xC119, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD5F0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F0A => {
                g.tick(8); g.a = 0xFC;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC36, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD059, g.a);
                g.tick(8); g.a = 0x54;
                g.tick(12); g.write8(0xD058, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD5F0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F28 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCF0D, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4F34); g.pc = 0x2817; return;
            }
            0x4F34 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xC111, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xC119, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4F45); g.pc = 0x2817; return;
            }
            0x4F45 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xD5F0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F50 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC109, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF10, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC57, g.a);
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(12); g.write8(0xCC58, g.a);
                g.tick(8); g.a = 0x07;
                g.tick(12); g.write8(0xD5F0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F6D => {
                g.tick(12); g.a = g.read8(0xCC57);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4F72;
                if g.should_yield() { return; }
                continue;
            }
            0x4F72 => {
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xD5F0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F78 => {
                g.tick(12); g.a = g.read8(0xD749);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F9E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F7F;
                if g.should_yield() { return; }
                continue;
            }
            0x4F7F => {
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F9E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F85;
                if g.should_yield() { return; }
                continue;
            }
            0x4F85 => {
                g.tick(12); g.set_hl(0xD749);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x28;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x4F94); g.pc = 0x3EB4; return;
            }
            0x4F94 => {
                g.tick(8); g.a = 0x29;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x4F9E => {
                g.tick(12); g.a = g.read8(0xD74A);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4FA4;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_06_4fa4(g: &mut Gb) {
    loop {
        match g.pc {
            0x4FA4 => {
                g.tick(12); g.set_hl(0xD74A);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.pc = 0x4FA9;
                if g.should_yield() { return; }
            }
            0x4FA9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4FBB => {
                g.tick(12); g.a = g.read8(0xCF0D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FCB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FC1;
                if g.should_yield() { return; }
                continue;
            }
            0x4FC1 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_hl(0x4FDC);
                g.tick(12);
                g.pc = 0x4FD6;
                if g.should_yield() { return; }
                continue;
            }
            0x4FCB => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FD3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FCE;
                if g.should_yield() { return; }
                continue;
            }
            0x4FCE => {
                g.tick(12); g.set_hl(0x4FFD);
                g.tick(12);
                g.pc = 0x4FD6;
                if g.should_yield() { return; }
                continue;
            }
            0x4FD3 => {
                g.tick(12); g.set_hl(0x5002);
                g.pc = 0x4FD6;
                if g.should_yield() { return; }
            }
            0x4FD6 => {
                g.tick(16); g.push16(0x4FD9); g.pc = 0x3C36; return;
            }
            0x4FD9 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4FE1 => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x4FE6); g.pc = 0x372F; return;
            }
            0x4FE6 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xCD4F, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xCD50, g.a);
                g.tick(8); g.a = 0x4C;
                g.tick(16); g.push16(0x4FFA); g.pc = 0x3EB4; return;
            }
            0x4FFA => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x502A => {
                g.tick(16); g.push16(0x502D); g.pc = 0x3C29; return;
            }
            0x502D => {
                g.tick(12); g.set_hl(0x5037);
                g.tick(12); g.a = g.read8(0xD5F3);
                g.tick(16); g.push16(0x5036); g.pc = 0x3D93; return;
            }
            0x5036 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x504D => {
                g.tick(16); g.push16(0x5050); g.pc = 0x505B; return;
            }
            0x5050 => {
                g.tick(16); g.push16(0x5053); g.pc = 0x50AB; return;
            }
            0x5053 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5054 => {
                g.tick(16); g.push16(0x5057); g.pc = 0x5162; return;
            }
            0x5057 => {
                g.tick(16); g.push16(0x505A); g.pc = 0x505B; return;
            }
            0x505A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x505B => {
                g.tick(12); g.a = g.read8(0xD74B);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5061;
                if g.should_yield() { return; }
                continue;
            }
            0x5061 => {
                g.tick(12); g.a = g.read8(0xD355);
                g.tick(8); g.alu_cp(0x7F);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x506E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5068;
                if g.should_yield() { return; }
                continue;
            }
            0x5068 => {
                g.tick(12); g.set_hl(0xD74B);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x506E => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_cp(0x08);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5074;
                if g.should_yield() { return; }
                continue;
            }
            0x5074 => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x20);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x507A;
                if g.should_yield() { return; }
                continue;
            }
            0x507A => {
                g.tick(8); g.a = 0x0F;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x5081); g.pc = 0x2817; return;
            }
            0x5081 => {
                g.tick(16); g.push16(0x5084); g.pc = 0x3415; return;
            }
            0x5084 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(8); g.a = 0x80;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC109, g.a);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xD5F3, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x509D => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x50A2;
                if g.should_yield() { return; }
                continue;
            }
            0x50A2 => {
                g.tick(16); g.push16(0x50A5); g.pc = 0x3DDB; return;
            }
            0x50A5 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD5F3, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x50AB => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_cp(0x09);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x50B1;
                if g.should_yield() { return; }
                continue;
            }
            0x50B1 => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x13);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x50B7;
                if g.should_yield() { return; }
                continue;
            }
            0x50B7 => {
                g.tick(8); g.a = 0x05;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x50BE); g.pc = 0x2817; return;
            }
            0x50BE => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(16); g.push16(0x50C4); g.pc = 0x514D; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_06_50c4(g: &mut Gb) {
    loop {
        match g.pc {
            0x50C4 => {
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD5F3, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x50CA => {
                g.tick(16); g.push16(0x50CD); g.pc = 0x50EF; return;
            }
            0x50CD => {
                g.tick(16); g.push16(0x50D0); g.pc = 0x50DB; return;
            }
            0x50D0 => {
                g.tick(12); g.set_hl(0xD74B);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD5F3, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x50DB => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC36, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD059, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(8); g.a = 0xA5;
                g.tick(12); g.write8(0xD058, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x50EF => {
                g.tick(12); g.a = g.read8(0xC134);
                g.tick(8); g.write8(0xFFEB, g.a);
                g.tick(12); g.a = g.read8(0xC136);
                g.tick(8); g.write8(0xFFEC, g.a);
                g.tick(12); g.a = g.read8(0xC234);
                g.tick(8); g.write8(0xFFED, g.a);
                g.tick(12); g.a = g.read8(0xC235);
                g.tick(8); g.write8(0xFFEE, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5104 => {
                g.tick(16); g.push16(0x5107); g.pc = 0x512A; return;
            }
            0x5107 => {
                g.tick(16); g.push16(0x510A); g.pc = 0x231C; return;
            }
            0x510A => {
                g.tick(16); g.push16(0x510D); g.pc = 0x3DDB; return;
            }
            0x510D => {
                g.tick(12); g.set_hl(0xD74B);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x10;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x511D); g.pc = 0x2817; return;
            }
            0x511D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD059, g.a);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD5F3, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x512A => {
                g.tick(8); g.a = g.read8(0xFFEB);
                g.tick(12); g.write8(0xC134, g.a);
                g.tick(8); g.a = g.read8(0xFFEC);
                g.tick(12); g.write8(0xC136, g.a);
                g.tick(8); g.a = g.read8(0xFFED);
                g.tick(12); g.write8(0xC234, g.a);
                g.tick(8); g.a = g.read8(0xFFEE);
                g.tick(12); g.write8(0xC235, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x513F => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5144;
                if g.should_yield() { return; }
                continue;
            }
            0x5144 => {
                g.tick(16); g.push16(0x5147); g.pc = 0x3DDB; return;
            }
            0x5147 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD5F3, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x514D => {
                g.tick(16); g.push16(0x5150); g.pc = 0x3415; return;
            }
            0x5150 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(8); g.a = 0x80;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC109, g.a);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5162 => {
                g.tick(12); g.a = g.read8(0xD74B);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5168;
                if g.should_yield() { return; }
                continue;
            }
            0x5168 => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_cp(0x09);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x516E;
                if g.should_yield() { return; }
                continue;
            }
            0x516E => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x13);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5174;
                if g.should_yield() { return; }
                continue;
            }
            0x5174 => {
                g.tick(8); g.a = 0x08;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.a = 0x0C;
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x517F); g.pc = 0x3488; return;
            }
            0x517F => {
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xC109, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x518B); g.pc = 0x2817; return;
            }
            0x518B => {
                g.tick(8); g.a = 0xFC;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5191 => {
                g.tick(16); g.push16(0x5194); g.pc = 0x50EF; return;
            }
            0x5194 => {
                g.tick(16); g.push16(0x5197); g.pc = 0x50DB; return;
            }
            0x5197 => {
                g.tick(12); g.set_hl(0xD74B);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xFC;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xD5F3, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x51A7 => {
                g.tick(16); g.push16(0x51AA); g.pc = 0x512A; return;
            }
            0x51AA => {
                g.tick(16); g.push16(0x51AD); g.pc = 0x231C; return;
            }
            0x51AD => {
                g.tick(16); g.push16(0x51B0); g.pc = 0x3DDB; return;
            }
            0x51B0 => {
                g.tick(12); g.set_hl(0xD74B);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xFC;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x51C1); g.pc = 0x2817; return;
            }
            0x51C1 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD059, g.a);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x09;
                g.tick(12); g.write8(0xD5F3, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x51CF => {
                g.tick(12); g.set_de(0x51F2);
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x13);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51E4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51D9;
                if g.should_yield() { return; }
                continue;
            }
            0x51D9 => {
                g.tick(12); g.set_hl(0x5A01);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x51E1); g.pc = 0x3E84; return;
            }
            0x51E1 => {
                g.tick(12); g.set_de(0x51F1);
                g.pc = 0x51E4;
                if g.should_yield() { return; }
            }
            0x51E4 => {
                g.tick(8); g.a = 0x08;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x51EB); g.pc = 0x363D; return;
            }
            0x51EB => {
                g.tick(8); g.a = 0x0A;
                g.tick(12); g.write8(0xD5F3, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_06_51f9(g: &mut Gb) {
    loop {
        match g.pc {
            0x51F9 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x51FF;
                if g.should_yield() { return; }
                continue;
            }
            0x51FF => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x5209); g.pc = 0x3EB4; return;
            }
            0x5209 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD5F3, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5234 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x58BB);
                g.tick(16); g.push16(0x523C); g.pc = 0x3E84; return;
            }
            0x523C => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5240 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x58C7);
                g.tick(16); g.push16(0x5248); g.pc = 0x3E84; return;
            }
            0x5248 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x524C => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x58E9);
                g.tick(16); g.push16(0x5254); g.pc = 0x3E84; return;
            }
            0x5254 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5258 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5911);
                g.tick(16); g.push16(0x5260); g.pc = 0x3E84; return;
            }
            0x5260 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5264 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x592C);
                g.tick(16); g.push16(0x526C); g.pc = 0x3E84; return;
            }
            0x526C => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5270 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x594A);
                g.tick(16); g.push16(0x5278); g.pc = 0x3E84; return;
            }
            0x5278 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x527C => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x598E);
                g.tick(16); g.push16(0x5284); g.pc = 0x3E84; return;
            }
            0x5284 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x528D => {
                g.tick(12); g.a = g.read8(0xD74B);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52A6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5294;
                if g.should_yield() { return; }
                continue;
            }
            0x5294 => {
                g.tick(12); g.set_hl(0x52AF);
                g.tick(16); g.push16(0x529A); g.pc = 0x3C36; return;
            }
            0x529A => {
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x529F); g.pc = 0x372F; return;
            }
            0x529F => {
                g.tick(8); g.a = 0x07;
                g.tick(12); g.write8(0xD5F3, g.a);
                g.tick(12);
                g.pc = 0x52AC;
                if g.should_yield() { return; }
                continue;
            }
            0x52A6 => {
                g.tick(12); g.set_hl(0x52B4);
                g.tick(16); g.push16(0x52AC); g.pc = 0x3C36; return;
            }
            0x52AC => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x52BA => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x59C5);
                g.tick(16); g.push16(0x52C2); g.pc = 0x3E84; return;
            }
            0x52C2 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x52C6 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x59D1);
                g.tick(16); g.push16(0x52CE); g.pc = 0x3E84; return;
            }
            0x52CE => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x52D2 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x59DD);
                g.tick(16); g.push16(0x52DA); g.pc = 0x3E84; return;
            }
            0x52DA => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x52F5 => {
                g.tick(16); g.push16(0x52F8); g.pc = 0x3C29; return;
            }
            0x52F8 => {
                g.tick(12); g.set_hl(0xD492);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5307);
                g.tick(12); g.a = g.read8(0xD5F6);
                g.tick(16); g.push16(0x5306); g.pc = 0x3D93; return;
            }
            0x5306 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5315 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD618, g.a);
                g.tick(12); g.set_hl(0xD753);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5321); g.pc = 0x5322; return;
            }
            0x5321 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5322 => {
                g.tick(12); g.a = g.read8(0xD754);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5328;
                if g.should_yield() { return; }
                continue;
            }
            0x5328 => {
                g.tick(12); g.set_hl(0x533B);
                g.tick(16); g.push16(0x532E); g.pc = 0x34BC; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_06_532e(g: &mut Gb) {
    loop {
        match g.pc {
            0x532E => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x532F;
                if g.should_yield() { return; }
                continue;
            }
            0x532F => {
                g.tick(8); g.a = 0xFC;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16);
                g.pc = 0x2817;
                return;
            }
            0x5344 => {
                g.tick(12); g.a = g.read8(0xCC57);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5349;
                if g.should_yield() { return; }
                continue;
            }
            0x5349 => {
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x5354); g.pc = 0x3488; return;
            }
            0x5354 => {
                g.tick(8); g.a = 0x04;
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x535B); g.pc = 0x34A1; return;
            }
            0x535B => {
                g.tick(16); g.push16(0x535E); g.pc = 0x216B; return;
            }
            0x535E => {
                g.tick(12); g.set_hl(0xCD60);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x10; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x0D;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x536A); g.pc = 0x2817; return;
            }
            0x536A => {
                g.tick(8); g.a = 0x3C;
                g.tick(8); g.write8(0xFFEB, g.a);
                g.tick(8); g.a = 0x30;
                g.tick(8); g.write8(0xFFEC, g.a);
                g.tick(8); g.a = 0x0C;
                g.tick(8); g.write8(0xFFED, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(8); g.write8(0xFFEE, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x5382); g.pc = 0x3295; return;
            }
            0x5382 => {
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(12); g.set_de(0x5392);
                g.tick(16); g.push16(0x538C); g.pc = 0x363D; return;
            }
            0x538C => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD5F6, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5397 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x539D;
                if g.should_yield() { return; }
                continue;
            }
            0x539D => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x53A7); g.pc = 0x3EB4; return;
            }
            0x53A7 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD5F6, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x53AD => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x53B5); g.pc = 0x329A; return;
            }
            0x53B5 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x53BF); g.pc = 0x3EB4; return;
            }
            0x53BF => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD5F6, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x53C9 => {
                g.tick(12); g.a = g.read8(0xCC57);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x53CE;
                if g.should_yield() { return; }
                continue;
            }
            0x53CE => {
                g.tick(8); g.a = 0x05;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x53D9); g.pc = 0x34A1; return;
            }
            0x53D9 => {
                g.tick(16); g.push16(0x53DC); g.pc = 0x216B; return;
            }
            0x53DC => {
                g.tick(12); g.set_hl(0xCD60);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x10; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x0E;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x53E8); g.pc = 0x2817; return;
            }
            0x53E8 => {
                g.tick(8); g.a = 0x3C;
                g.tick(8); g.write8(0xFFEB, g.a);
                g.tick(8); g.a = 0x40;
                g.tick(8); g.write8(0xFFEC, g.a);
                g.tick(8); g.a = 0x16;
                g.tick(8); g.write8(0xFFED, g.a);
                g.tick(8); g.a = 0x10;
                g.tick(8); g.write8(0xFFEE, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x5400); g.pc = 0x3295; return;
            }
            0x5400 => {
                g.tick(8); g.a = 0x05;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(12); g.set_de(0x5410);
                g.tick(16); g.push16(0x540A); g.pc = 0x363D; return;
            }
            0x540A => {
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD5F6, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5416 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x541C;
                if g.should_yield() { return; }
                continue;
            }
            0x541C => {
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x5426); g.pc = 0x3EB4; return;
            }
            0x5426 => {
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xD5F6, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x542C => {
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x5434); g.pc = 0x329A; return;
            }
            0x5434 => {
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x543E); g.pc = 0x3EB4; return;
            }
            0x543E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD5F6, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x546F => {
                g.tick(12); g.set_hl(0x54AE);
                g.tick(16); g.push16(0x5475); g.pc = 0x3C36; return;
            }
            0x5475 => {
                g.tick(16); g.push16(0x5478); g.pc = 0x35EF; return;
            }
            0x5478 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5486;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x547E;
                if g.should_yield() { return; }
                continue;
            }
            0x547E => {
                g.tick(12); g.set_hl(0x54B3);
                g.tick(16); g.push16(0x5484); g.pc = 0x3C36; return;
            }
            0x5484 => {
                g.tick(12);
                g.pc = 0x54AB;
                return;
            }
            0x5486 => {
                g.tick(12); g.set_hl(0x54B8);
                g.tick(16); g.push16(0x548C); g.pc = 0x3C36; return;
            }
            0x548C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB3, g.a);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(12); g.write8(0xCF10, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCC57, g.a);
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(12); g.write8(0xCC58, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x54A6); g.pc = 0x3290; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_06_54a6(g: &mut Gb) {
    loop {
        match g.pc {
            0x54A6 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD5F6, g.a);
                g.pc = 0x54AB;
                if g.should_yield() { return; }
            }
            0x54AB => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x54C3 => {
                g.tick(12); g.set_hl(0x54E4);
                g.tick(16); g.push16(0x54C9); g.pc = 0x3C36; return;
            }
            0x54C9 => {
                g.tick(16); g.push16(0x54CC); g.pc = 0x35EF; return;
            }
            0x54CC => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.alu_cp(0x00);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54DB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54D3;
                if g.should_yield() { return; }
                continue;
            }
            0x54D3 => {
                g.tick(12); g.set_hl(0x54E9);
                g.tick(16); g.push16(0x54D9); g.pc = 0x3C36; return;
            }
            0x54D9 => {
                g.tick(12);
                g.pc = 0x54E1;
                if g.should_yield() { return; }
                continue;
            }
            0x54DB => {
                g.tick(12); g.set_hl(0x54EE);
                g.tick(16); g.push16(0x54E1); g.pc = 0x3C36; return;
            }
            0x54E1 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x54F4 => {
                g.tick(12); g.set_hl(0x551A);
                g.tick(16); g.push16(0x54FA); g.pc = 0x3C36; return;
            }
            0x54FA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(12); g.write8(0xCF10, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCC57, g.a);
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(12); g.write8(0xCC58, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x5512); g.pc = 0x3290; return;
            }
            0x5512 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD5F6, g.a);
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x553D => {
                g.tick(16); g.push16(0x5540); g.pc = 0x3C29; return;
            }
            0x5540 => {
                g.tick(12); g.set_hl(0x555A);
                g.tick(12); g.a = g.read8(0xD60E);
                g.tick(16);
                g.pc = 0x3D93;
                return;
            }
            0x5549 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xD60E, g.a);
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x5564 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5549;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x556C;
                if g.should_yield() { return; }
                continue;
            }
            0x556C => {
                g.tick(8); g.a = 0xF0;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.set_hl(0xD75A);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x557D); g.pc = 0x2817; return;
            }
            0x557D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xD60E, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5585 => {
                g.tick(12); g.a = g.read8(0xD75A);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55B4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x558C;
                if g.should_yield() { return; }
                continue;
            }
            0x558C => {
                g.tick(12); g.set_hl(0x5607);
                g.tick(16); g.push16(0x5592); g.pc = 0x34BC; return;
            }
            0x5592 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x55B4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5594;
                if g.should_yield() { return; }
                continue;
            }
            0x5594 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x01);
                g.tick(8); g.a = 0x08;
                g.tick(8); g.b = 0x00;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55A3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x559F;
                if g.should_yield() { return; }
                continue;
            }
            0x559F => {
                g.tick(8); g.a = 0x04;
                g.tick(8); g.b = 0x04;
                g.pc = 0x55A3;
                if g.should_yield() { return; }
            }
            0x55A3 => {
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xC129, g.a);
                g.tick(16); g.push16(0x55AD); g.pc = 0x3DDB; return;
            }
            0x55AD => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16);
                g.pc = 0x2817;
                return;
            }
            0x55B4 => {
                g.tick(12); g.a = g.read8(0xD759);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x55BA;
                if g.should_yield() { return; }
                continue;
            }
            0x55BA => {
                g.tick(12); g.set_hl(0x560C);
                g.tick(16); g.push16(0x55C0); g.pc = 0x34BC; return;
            }
            0x55C0 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x55C1;
                if g.should_yield() { return; }
                continue;
            }
            0x55C1 => {
                g.tick(12); g.a = g.read8(0xD6FF);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55CA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55C7;
                if g.should_yield() { return; }
                continue;
            }
            0x55C7 => {
                g.tick(16); g.push16(0x55CA); g.pc = 0x2233; return;
            }
            0x55CA => {
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0xDE;
                g.tick(16); g.push16(0x55D1); g.pc = 0x2211; return;
            }
            0x55D1 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0xF0;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x14);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55ED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55E0;
                if g.should_yield() { return; }
                continue;
            }
            0x55E0 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(16); g.push16(0x55EB); g.pc = 0x34FD; return;
            }
            0x55EB => {
                g.tick(8); g.write8(g.hl(), 0x19);
                g.pc = 0x55ED;
                if g.should_yield() { return; }
            }
            0x55ED => {
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x55F7); g.pc = 0x3EB4; return;
            }
            0x55F7 => {
                g.tick(12); g.set_de(0x5611);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x5601); g.pc = 0x363D; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_06_5601(g: &mut Gb) {
    loop {
        match g.pc {
            0x5601 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD60E, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5615 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16);
                g.pc = 0x3488;
                return;
            }
            0x561F => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5625;
                if g.should_yield() { return; }
                continue;
            }
            0x5625 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x5630); g.pc = 0x2817; return;
            }
            0x5630 => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x570D);
                g.tick(12); g.set_de(0x5712);
                g.tick(16); g.push16(0x5640); g.pc = 0x32F0; return;
            }
            0x5640 => {
                g.tick(8); g.a = 0xE1;
                g.tick(12); g.write8(0xD058, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD05C, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(16); g.push16(0x5650); g.pc = 0x5615; return;
            }
            0x5650 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD60E, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5656 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5549;
                    return;
                }
                g.tick(12);
                g.pc = 0x565E;
                if g.should_yield() { return; }
                continue;
            }
            0x565E => {
                g.tick(16); g.push16(0x5661); g.pc = 0x5615; return;
            }
            0x5661 => {
                g.tick(8); g.a = 0xF0;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.set_hl(0xD759);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x5672); g.pc = 0x2817; return;
            }
            0x5672 => {
                g.tick(16); g.push16(0x5675); g.pc = 0x2233; return;
            }
            0x5675 => {
                g.tick(8); g.b = 0x02;
                g.tick(12); g.set_hl(0x59BD);
                g.tick(16); g.push16(0x567D); g.pc = 0x3E84; return;
            }
            0x567D => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x5684); g.pc = 0x353E; return;
            }
            0x5684 => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x14);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5690;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x568B;
                if g.should_yield() { return; }
                continue;
            }
            0x568B => {
                g.tick(12); g.set_de(0x56A8);
                g.tick(12);
                g.pc = 0x5693;
                if g.should_yield() { return; }
                continue;
            }
            0x5690 => {
                g.tick(12); g.set_de(0x56A0);
                g.pc = 0x5693;
                if g.should_yield() { return; }
            }
            0x5693 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x569A); g.pc = 0x363D; return;
            }
            0x569A => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD60E, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56B0 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x56B6;
                if g.should_yield() { return; }
                continue;
            }
            0x56B6 => {
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x56C0); g.pc = 0x3EB4; return;
            }
            0x56C0 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(16); g.push16(0x56C7); g.pc = 0x216B; return;
            }
            0x56C7 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD60E, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56F0 => {
                g.tick(12); g.a = g.read8(0xD759);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56FF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56F7;
                if g.should_yield() { return; }
                continue;
            }
            0x56F7 => {
                g.tick(12); g.set_hl(0x5717);
                g.tick(16); g.push16(0x56FD); g.pc = 0x3C36; return;
            }
            0x56FD => {
                g.tick(12);
                g.pc = 0x5705;
                if g.should_yield() { return; }
                continue;
            }
            0x56FF => {
                g.tick(12); g.set_hl(0x5708);
                g.tick(16); g.push16(0x5705); g.pc = 0x3C36; return;
            }
            0x5705 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x571D => {
                g.tick(12); g.a = g.read8(0xD75A);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x574D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5724;
                if g.should_yield() { return; }
                continue;
            }
            0x5724 => {
                g.tick(12); g.set_hl(0x5779);
                g.tick(16); g.push16(0x572A); g.pc = 0x3C36; return;
            }
            0x572A => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x578E);
                g.tick(12); g.set_de(0x578E);
                g.tick(16); g.push16(0x573A); g.pc = 0x32F0; return;
            }
            0x573A => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x5742); g.pc = 0x3306; return;
            }
            0x5742 => {
                g.tick(16); g.push16(0x5745); g.pc = 0x3273; return;
            }
            0x5745 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD60E, g.a);
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x574D => {
                g.tick(12); g.set_hl(0x5793);
                g.tick(16); g.push16(0x5753); g.pc = 0x3C36; return;
            }
            0x5753 => {
                g.tick(12); g.set_bc(0xE401);
                g.tick(16); g.push16(0x5759); g.pc = 0x3E3F; return;
            }
            0x5759 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5763;
                    return;
                }
                g.tick(8);
                g.pc = 0x575B;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_06_575b(g: &mut Gb) {
    loop {
        match g.pc {
            0x575B => {
                g.tick(12); g.set_hl(0x5789);
                g.tick(16); g.push16(0x5761); g.pc = 0x3C36; return;
            }
            0x5761 => {
                g.tick(12);
                g.pc = 0x5776;
                if g.should_yield() { return; }
                continue;
            }
            0x5763 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_hl(0x577E);
                g.tick(16); g.push16(0x576E); g.pc = 0x3C36; return;
            }
            0x576E => {
                g.tick(8); g.b = 0x1D;
                g.tick(12); g.set_hl(0x40AF);
                g.tick(16); g.push16(0x5776); g.pc = 0x3E84; return;
            }
            0x5776 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x57AD => {
                g.tick(8); g.a = g.read8(0xFFD3);
                g.tick(8); g.alu_cp(0xB4);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x57BB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57B3;
                if g.should_yield() { return; }
                continue;
            }
            0x57B3 => {
                g.tick(12); g.set_hl(0x57D0);
                g.tick(16); g.push16(0x57B9); g.pc = 0x3C36; return;
            }
            0x57B9 => {
                g.tick(12);
                g.pc = 0x57CD;
                if g.should_yield() { return; }
                continue;
            }
            0x57BB => {
                g.tick(8); g.alu_cp(0x64);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x57C7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57BF;
                if g.should_yield() { return; }
                continue;
            }
            0x57BF => {
                g.tick(12); g.set_hl(0x57D5);
                g.tick(16); g.push16(0x57C5); g.pc = 0x3C36; return;
            }
            0x57C5 => {
                g.tick(12);
                g.pc = 0x57CD;
                if g.should_yield() { return; }
                continue;
            }
            0x57C7 => {
                g.tick(12); g.set_hl(0x57DA);
                g.tick(16); g.push16(0x57CD); g.pc = 0x3C36; return;
            }
            0x57CD => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x57E0 => {
                g.tick(8); g.a = g.read8(0xFFD3);
                g.tick(8); g.alu_cp(0xB4);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x57EE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57E6;
                if g.should_yield() { return; }
                continue;
            }
            0x57E6 => {
                g.tick(12); g.set_hl(0x580F);
                g.tick(16); g.push16(0x57EC); g.pc = 0x3C36; return;
            }
            0x57EC => {
                g.tick(12);
                g.pc = 0x580C;
                if g.should_yield() { return; }
                continue;
            }
            0x57EE => {
                g.tick(8); g.alu_cp(0x78);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x57FA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57F2;
                if g.should_yield() { return; }
                continue;
            }
            0x57F2 => {
                g.tick(12); g.set_hl(0x5814);
                g.tick(16); g.push16(0x57F8); g.pc = 0x3C36; return;
            }
            0x57F8 => {
                g.tick(12);
                g.pc = 0x580C;
                if g.should_yield() { return; }
                continue;
            }
            0x57FA => {
                g.tick(8); g.alu_cp(0x3C);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5806;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57FE;
                if g.should_yield() { return; }
                continue;
            }
            0x57FE => {
                g.tick(12); g.set_hl(0x5819);
                g.tick(16); g.push16(0x5804); g.pc = 0x3C36; return;
            }
            0x5804 => {
                g.tick(12);
                g.pc = 0x580C;
                if g.should_yield() { return; }
                continue;
            }
            0x5806 => {
                g.tick(12); g.set_hl(0x581E);
                g.tick(16); g.push16(0x580C); g.pc = 0x3C36; return;
            }
            0x580C => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5841 => {
                g.tick(16); g.push16(0x5844); g.pc = 0x3C29; return;
            }
            0x5844 => {
                g.tick(12); g.set_hl(0xD492);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(8); g.push16(g.hl());
                if !g.flag_z() {
                    g.tick(16); g.push16(0x5854); g.pc = 0x5884; return;
                }
                g.tick(12);
                g.pc = 0x5854;
                if g.should_yield() { return; }
                continue;
            }
            0x5854 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x585C); g.pc = 0x5875; return;
                }
                g.tick(12);
                g.pc = 0x585C;
                if g.should_yield() { return; }
                continue;
            }
            0x585C => {
                g.tick(12); g.set_hl(0x5895);
                g.tick(12); g.a = g.read8(0xD629);
                g.tick(16); g.push16(0x5865); g.pc = 0x3D93; return;
            }
            0x5865 => {
                g.tick(16); g.push16(0x5868); g.pc = 0x5869; return;
            }
            0x5868 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5869 => {
                g.tick(12); g.set_hl(0xD770);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x586F;
                if g.should_yield() { return; }
                continue;
            }
            0x586F => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5872;
                if g.should_yield() { return; }
                continue;
            }
            0x5872 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5875 => {
                g.tick(16); g.push16(0x5878); g.pc = 0x3E6D; return;
            }
            0x5878 => {
                g.tick(8); g.a = g.read8(0xFFD3);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFD4);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(8); g.alu_and(0x0E);
                g.tick(12); g.write8(0xD742, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5884 => {
                g.tick(12); g.set_hl(0xD802);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x588A;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

