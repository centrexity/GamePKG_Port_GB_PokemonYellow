// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x07 (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_07_4c89(g: &mut Gb) {
    loop {
        match g.pc {
            0x4C89 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C8A => {
                g.tick(12); g.a = g.read8(0xD74D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C96;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C91;
                if g.should_yield() { return; }
                continue;
            }
            0x4C91 => {
                g.tick(12); g.set_hl(0x4D0D);
                g.tick(12);
                g.pc = 0x4C99;
                if g.should_yield() { return; }
                continue;
            }
            0x4C96 => {
                g.tick(12); g.set_hl(0x4D17);
                g.pc = 0x4C99;
                if g.should_yield() { return; }
            }
            0x4C99 => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD36B, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD36C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4CA8 => {
                g.tick(16); g.push16(0x4CAB); g.pc = 0x231C; return;
            }
            0x4CAB => {
                g.tick(8); g.a = 0x04;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4CB2); g.pc = 0x2817; return;
            }
            0x4CB2 => {
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(12); g.set_de(0x4CC8);
                g.tick(16); g.push16(0x4CBB); g.pc = 0x3509; return;
            }
            0x4CBB => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(16); g.push16(0x4CC2); g.pc = 0x3415; return;
            }
            0x4CC2 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD60C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4CCD => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4CD2;
                if g.should_yield() { return; }
                continue;
            }
            0x4CD2 => {
                g.tick(16); g.push16(0x4CD5); g.pc = 0x3DDB; return;
            }
            0x4CD5 => {
                g.tick(8); g.a = 0x05;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4CDC); g.pc = 0x2817; return;
            }
            0x4CDC => {
                g.tick(12); g.set_bc(0x4601);
                g.tick(16); g.push16(0x4CE2); g.pc = 0x3E3F; return;
            }
            0x4CE2 => {
                g.tick(12); g.set_hl(0xD74D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD60C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4CED => {
                g.tick(12); g.set_hl(0xD74B);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4CF3;
                if g.should_yield() { return; }
                continue;
            }
            0x4CF3 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(4, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x10; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4CF8;
                if g.should_yield() { return; }
                continue;
            }
            0x4CF8 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x4D02); g.pc = 0x3EB4; return;
            }
            0x4D02 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x4D0C); g.pc = 0x3EB4; return;
            }
            0x4D0C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D79 => {
                g.tick(16); g.push16(0x4D7C); g.pc = 0x3C29; return;
            }
            0x4D7C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D89 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5C0F);
                g.tick(16); g.push16(0x4D91); g.pc = 0x3E84; return;
            }
            0x4D91 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4D95 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5C03);
                g.tick(16); g.push16(0x4D9D); g.pc = 0x3E84; return;
            }
            0x4D9D => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4DD3 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x4DE9 => {
                g.tick(12); g.set_hl(0x4DFA);
                g.tick(16); g.push16(0x4DEF); g.pc = 0x3C36; return;
            }
            0x4DEF => {
                g.tick(8); g.a = 0x05;
                g.tick(16); g.push16(0x4DF4); g.pc = 0x118B; return;
            }
            0x4DF4 => {
                g.tick(16); g.push16(0x4DF7); g.pc = 0x373E; return;
            }
            0x4DF7 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4E3C => {
                g.tick(16); g.push16(0x4E3F); g.pc = 0x3C29; return;
            }
            0x4E3F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E4B => {
                g.tick(8); g.a = 0x03;
                g.tick(16); g.push16(0x4E50); g.pc = 0x118B; return;
            }
            0x4E50 => {
                g.tick(16); g.push16(0x4E53); g.pc = 0x373E; return;
            }
            0x4E53 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_07_4e92(g: &mut Gb) {
    loop {
        match g.pc {
            0x4E92 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x4ECF => {
                g.tick(16); g.push16(0x4ED2); g.pc = 0x3C29; return;
            }
            0x4ED2 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4EDA => {
                g.tick(8); g.b = 0xE4;
                g.tick(8); g.a = 0x1C;
                g.tick(16); g.push16(0x4EE1); g.pc = 0x3EB4; return;
            }
            0x4EE1 => {
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EEC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EE4;
                if g.should_yield() { return; }
                continue;
            }
            0x4EE4 => {
                g.tick(12); g.set_hl(0x4EFA);
                g.tick(16); g.push16(0x4EEA); g.pc = 0x3C36; return;
            }
            0x4EEA => {
                g.tick(12);
                g.pc = 0x4EF2;
                if g.should_yield() { return; }
                continue;
            }
            0x4EEC => {
                g.tick(12); g.set_hl(0x4EF5);
                g.tick(16); g.push16(0x4EF2); g.pc = 0x3C36; return;
            }
            0x4EF2 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4F40 => {
                g.tick(16); g.push16(0x4F43); g.pc = 0x3C29; return;
            }
            0x4F43 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F4D => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.a = g.read8(0xD75B);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FBF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F59;
                if g.should_yield() { return; }
                continue;
            }
            0x4F59 => {
                g.tick(12); g.set_hl(0x4FC8);
                g.tick(16); g.push16(0x4F5F); g.pc = 0x3C36; return;
            }
            0x4F5F => {
                g.tick(12); g.a = g.read8(0xD46F);
                g.tick(8); g.alu_cp(0x93);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4FB3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F66;
                if g.should_yield() { return; }
                continue;
            }
            0x4F66 => {
                g.tick(12); g.set_hl(0x4FCE);
                g.tick(16); g.push16(0x4F6C); g.pc = 0x3C36; return;
            }
            0x4F6C => {
                g.tick(16); g.push16(0x4F6F); g.pc = 0x35EF; return;
            }
            0x4F6F => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FB6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F75;
                if g.should_yield() { return; }
                continue;
            }
            0x4F75 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(8); g.a = 0x99;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(16); g.push16(0x4F85); g.pc = 0x2E93; return;
            }
            0x4F85 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_bc(0x990A);
                g.tick(16); g.push16(0x4F90); g.pc = 0x3E59; return;
            }
            0x4F90 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4FB3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F92;
                if g.should_yield() { return; }
                continue;
            }
            0x4F92 => {
                g.tick(12); g.a = g.read8(0xCCD3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x4F99); g.pc = 0x3852; return;
                }
                g.tick(12);
                g.pc = 0x4F99;
                if g.should_yield() { return; }
                continue;
            }
            0x4F99 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_hl(0x4FD3);
                g.tick(16); g.push16(0x4FA4); g.pc = 0x3C36; return;
            }
            0x4FA4 => {
                g.tick(8); g.a = 0x34;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x4FAE); g.pc = 0x3EB4; return;
            }
            0x4FAE => {
                g.tick(12); g.set_hl(0xD75B);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.pc = 0x4FB3;
                if g.should_yield() { return; }
            }
            0x4FB3 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4FB6 => {
                g.tick(12); g.set_hl(0x4FDF);
                g.tick(16); g.push16(0x4FBC); g.pc = 0x3C36; return;
            }
            0x4FBC => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4FBF => {
                g.tick(12); g.set_hl(0x4FD9);
                g.tick(16); g.push16(0x4FC5); g.pc = 0x3C36; return;
            }
            0x4FC5 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4FEA => {
                g.tick(8); g.a = 0x99;
                g.tick(16); g.push16(0x4FEF); g.pc = 0x118B; return;
            }
            0x4FEF => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4FF7 => {
                g.tick(8); g.a = 0xB9;
                g.tick(16); g.push16(0x4FFC); g.pc = 0x118B; return;
            }
            0x4FFC => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5004 => {
                g.tick(8); g.a = 0x60;
                g.tick(16); g.push16(0x5009); g.pc = 0x118B; return;
            }
            0x5009 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5044 => {
                g.tick(16); g.push16(0x5047); g.pc = 0x3C29; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_07_5047(g: &mut Gb) {
    loop {
        match g.pc {
            0x5047 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x504F => {
                g.tick(12); g.a = g.read8(0xD75E);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x505F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5056;
                if g.should_yield() { return; }
                continue;
            }
            0x5056 => {
                g.tick(12); g.set_hl(0x5137);
                g.tick(16); g.push16(0x505C); g.pc = 0x3C36; return;
            }
            0x505C => {
                g.tick(16);
                g.pc = 0x50FD;
                if g.should_yield() { return; }
                continue;
            }
            0x505F => {
                g.tick(8); g.b = 0x2D;
                g.tick(16); g.push16(0x5064); g.pc = 0x3422; return;
            }
            0x5064 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5095;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5066;
                if g.should_yield() { return; }
                continue;
            }
            0x5066 => {
                g.tick(12); g.set_hl(0x5127);
                g.tick(16); g.push16(0x506C); g.pc = 0x3C36; return;
            }
            0x506C => {
                g.tick(12); g.set_bc(0x0601);
                g.tick(16); g.push16(0x5072); g.pc = 0x3E3F; return;
            }
            0x5072 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x508D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5074;
                if g.should_yield() { return; }
                continue;
            }
            0x5074 => {
                g.tick(8); g.a = 0x2D;
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(8); g.b = 0x05;
                g.tick(12); g.set_hl(0x7DBB);
                g.tick(16); g.push16(0x5080); g.pc = 0x3E84; return;
            }
            0x5080 => {
                g.tick(12); g.set_hl(0xD75E);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x512C);
                g.tick(16); g.push16(0x508B); g.pc = 0x3C36; return;
            }
            0x508B => {
                g.tick(12);
                g.pc = 0x50FD;
                if g.should_yield() { return; }
                continue;
            }
            0x508D => {
                g.tick(12); g.set_hl(0x513C);
                g.tick(16); g.push16(0x5093); g.pc = 0x3C36; return;
            }
            0x5093 => {
                g.tick(12);
                g.pc = 0x50FD;
                if g.should_yield() { return; }
                continue;
            }
            0x5095 => {
                g.tick(12); g.set_hl(0x5118);
                g.tick(16); g.push16(0x509B); g.pc = 0x3C36; return;
            }
            0x509B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.write8(0xCC2A, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCC29, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC28, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCC24, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC25, g.a);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x040F);
                g.tick(16); g.push16(0x50C4); g.pc = 0x16F0; return;
            }
            0x50C4 => {
                g.tick(16); g.push16(0x50C7); g.pc = 0x231C; return;
            }
            0x50C7 => {
                g.tick(12); g.set_hl(0xC3CA);
                g.tick(12); g.set_de(0x5100);
                g.tick(16); g.push16(0x50D0); g.pc = 0x1723; return;
            }
            0x50D0 => {
                g.tick(12); g.set_hl(0xC3E4);
                g.tick(12); g.set_de(0x510F);
                g.tick(16); g.push16(0x50D9); g.pc = 0x1723; return;
            }
            0x50D9 => {
                g.tick(12); g.set_hl(0x511D);
                g.tick(16); g.push16(0x50DF); g.pc = 0x3C36; return;
            }
            0x50DF => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x50E7); g.pc = 0x3AAB; return;
            }
            0x50E7 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50F7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50EB;
                if g.should_yield() { return; }
                continue;
            }
            0x50EB => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50F7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50F1;
                if g.should_yield() { return; }
                continue;
            }
            0x50F1 => {
                g.tick(12); g.set_hl(0x5122);
                g.tick(16); g.push16(0x50F7); g.pc = 0x3C36; return;
            }
            0x50F7 => {
                g.tick(12); g.set_hl(0x5132);
                g.tick(16); g.push16(0x50FD); g.pc = 0x3C36; return;
            }
            0x50FD => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5142 => {
                g.tick(12); g.set_hl(0x514B);
                g.tick(16); g.push16(0x5148); g.pc = 0x3C36; return;
            }
            0x5148 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5151 => {
                g.tick(12); g.a = g.read8(0xD75E);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                g.tick(12); g.set_hl(0x5169);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x515E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x515B;
                if g.should_yield() { return; }
                continue;
            }
            0x515B => {
                g.tick(12); g.set_hl(0x5164);
                g.pc = 0x515E;
                if g.should_yield() { return; }
            }
            0x515E => {
                g.tick(16); g.push16(0x5161); g.pc = 0x3C36; return;
            }
            0x5161 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x51B0 => {
                g.tick(16); g.push16(0x51B3); g.pc = 0x3C29; return;
            }
            0x51B3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x51C1 => {
                g.tick(12); g.a = g.read8(0xD7DF);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51D0;
                    return;
                }
                g.tick(8);
                g.pc = 0x51C8;
                if g.should_yield() { return; }
                continue;
            }
            0x51C8 => {
                g.tick(12); g.set_hl(0x51D9);
                g.tick(16); g.push16(0x51CE); g.pc = 0x3C36; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_07_51ce(g: &mut Gb) {
    loop {
        match g.pc {
            0x51CE => {
                g.tick(12);
                g.pc = 0x51D6;
                if g.should_yield() { return; }
                continue;
            }
            0x51D0 => {
                g.tick(12); g.set_hl(0x51DE);
                g.tick(16); g.push16(0x51D6); g.pc = 0x3C36; return;
            }
            0x51D6 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x51E4 => {
                g.tick(12); g.a = g.read8(0xD7DF);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51F3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51EB;
                if g.should_yield() { return; }
                continue;
            }
            0x51EB => {
                g.tick(12); g.set_hl(0x51FC);
                g.tick(16); g.push16(0x51F1); g.pc = 0x3C36; return;
            }
            0x51F1 => {
                g.tick(12);
                g.pc = 0x51F9;
                if g.should_yield() { return; }
                continue;
            }
            0x51F3 => {
                g.tick(12); g.set_hl(0x5201);
                g.tick(16); g.push16(0x51F9); g.pc = 0x3C36; return;
            }
            0x51F9 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x520B => {
                g.tick(8); g.a = 0x2F;
                g.tick(16); g.push16(0x5210); g.pc = 0x118B; return;
            }
            0x5210 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5218 => {
                g.tick(8); g.a = 0xA7;
                g.tick(16); g.push16(0x521D); g.pc = 0x118B; return;
            }
            0x521D => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5221 => {
                g.tick(12); g.a = g.read8(0xD76B);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x524B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5228;
                if g.should_yield() { return; }
                continue;
            }
            0x5228 => {
                g.tick(12); g.set_hl(0x5254);
                g.tick(16); g.push16(0x522E); g.pc = 0x3C36; return;
            }
            0x522E => {
                g.tick(12); g.set_bc(0x4901);
                g.tick(16); g.push16(0x5234); g.pc = 0x3E3F; return;
            }
            0x5234 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5243;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5236;
                if g.should_yield() { return; }
                continue;
            }
            0x5236 => {
                g.tick(12); g.set_hl(0x5259);
                g.tick(16); g.push16(0x523C); g.pc = 0x3C36; return;
            }
            0x523C => {
                g.tick(12); g.set_hl(0xD76B);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x5251;
                if g.should_yield() { return; }
                continue;
            }
            0x5243 => {
                g.tick(12); g.set_hl(0x5263);
                g.tick(16); g.push16(0x5249); g.pc = 0x3C36; return;
            }
            0x5249 => {
                g.tick(12);
                g.pc = 0x5251;
                if g.should_yield() { return; }
                continue;
            }
            0x524B => {
                g.tick(12); g.set_hl(0x5268);
                g.tick(16); g.push16(0x5251); g.pc = 0x3C36; return;
            }
            0x5251 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x52B6 => {
                g.tick(16); g.push16(0x52B9); g.pc = 0x3C29; return;
            }
            0x52B9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x52C3 => {
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x52C8); g.pc = 0x118B; return;
            }
            0x52C8 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x52CC => {
                g.tick(12); g.a = g.read8(0xD7DF);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52DB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52D3;
                if g.should_yield() { return; }
                continue;
            }
            0x52D3 => {
                g.tick(12); g.set_hl(0x52E4);
                g.tick(16); g.push16(0x52D9); g.pc = 0x3C36; return;
            }
            0x52D9 => {
                g.tick(12);
                g.pc = 0x52E1;
                if g.should_yield() { return; }
                continue;
            }
            0x52DB => {
                g.tick(12); g.set_hl(0x52E9);
                g.tick(16); g.push16(0x52E1); g.pc = 0x3C36; return;
            }
            0x52E1 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x531A => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x531D => {
                g.tick(16); g.push16(0x5320); g.pc = 0x3C36; return;
            }
            0x5320 => {
                g.tick(16); g.push16(0x5323); g.pc = 0x35EF; return;
            }
            0x5323 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5328 => {
                g.tick(12); g.set_hl(0xD272);
                g.tick(12); g.set_bc(0x000B);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x5334); g.pc = 0x3A74; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_07_5334(g: &mut Gb) {
    loop {
        match g.pc {
            0x5334 => {
                g.tick(12); g.set_de(0xD157);
                g.tick(8); g.c = 0x0B;
                g.tick(16); g.push16(0x533C); g.pc = 0x534F; return;
            }
            0x533C => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x535A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x533E;
                if g.should_yield() { return; }
                continue;
            }
            0x533E => {
                g.tick(12); g.set_hl(0xD176);
                g.tick(12); g.set_bc(0x002C);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x534A); g.pc = 0x3A74; return;
            }
            0x534A => {
                g.tick(12); g.set_de(0xD358);
                g.tick(8); g.c = 0x02;
                g.pc = 0x534F;
                if g.should_yield() { return; }
            }
            0x534F => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x535A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5353;
                if g.should_yield() { return; }
                continue;
            }
            0x5353 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x534F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5358;
                if g.should_yield() { return; }
                continue;
            }
            0x5358 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x535A => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x535F => {
                g.tick(16); g.push16(0x5362); g.pc = 0x36EC; return;
            }
            0x5362 => {
                g.tick(12); g.set_hl(0x53BB);
                g.tick(16); g.push16(0x5368); g.pc = 0x531D; return;
            }
            0x5368 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53B6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x536A;
                if g.should_yield() { return; }
                continue;
            }
            0x536A => {
                g.tick(12); g.set_hl(0x53C0);
                g.tick(16); g.push16(0x5370); g.pc = 0x3C36; return;
            }
            0x5370 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(16); g.push16(0x537D); g.pc = 0x11C8; return;
            }
            0x537D => {
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x5381); g.pc = 0x3DD8; return;
            }
            0x5381 => {
                g.tick(16); g.push16(0x5384); g.pc = 0x3DC2; return;
            }
            0x5384 => {
                g.tick(16); g.push16(0x5387); g.pc = 0x1E6F; return;
            }
            0x5387 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x53B6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x538A;
                if g.should_yield() { return; }
                continue;
            }
            0x538A => {
                g.tick(16); g.push16(0x538D); g.pc = 0x1394; return;
            }
            0x538D => {
                g.tick(16); g.push16(0x5390); g.pc = 0x5328; return;
            }
            0x5390 => {
                g.tick(12); g.set_hl(0x53D9);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x53B0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5395;
                if g.should_yield() { return; }
                continue;
            }
            0x5395 => {
                g.tick(12); g.set_hl(0x53C5);
                g.tick(16); g.push16(0x539B); g.pc = 0x531D; return;
            }
            0x539B => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53B6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x539D;
                if g.should_yield() { return; }
                continue;
            }
            0x539D => {
                g.tick(12); g.set_hl(0x53CA);
                g.tick(16); g.push16(0x53A3); g.pc = 0x3C36; return;
            }
            0x53A3 => {
                g.tick(8); g.b = 0x01;
                g.tick(12); g.set_hl(0x62CD);
                g.tick(16); g.push16(0x53AB); g.pc = 0x3E84; return;
            }
            0x53AB => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x53B6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53AD;
                if g.should_yield() { return; }
                continue;
            }
            0x53AD => {
                g.tick(12); g.set_hl(0x53CF);
                g.pc = 0x53B0;
                if g.should_yield() { return; }
            }
            0x53B0 => {
                g.tick(16); g.push16(0x53B3); g.pc = 0x3C36; return;
            }
            0x53B3 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x53B6 => {
                g.tick(12); g.set_hl(0x53D4);
                g.tick(12);
                g.pc = 0x53B0;
                if g.should_yield() { return; }
                continue;
            }
            0x5404 => {
                g.tick(16); g.push16(0x5407); g.pc = 0x3C29; return;
            }
            0x5407 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5418 => {
                g.tick(8); g.a = 0x24;
                g.tick(16); g.push16(0x541D); g.pc = 0x118B; return;
            }
            0x541D => {
                g.tick(16); g.push16(0x5420); g.pc = 0x373E; return;
            }
            0x5420 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x545A => {
                g.tick(16); g.push16(0x545D); g.pc = 0x3C29; return;
            }
            0x545D => {
                g.tick(12); g.set_hl(0xD802);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5495;
                    return;
                }
                g.tick(8);
                g.pc = 0x5464;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_07_5464(g: &mut Gb) {
    loop {
        match g.pc {
            0x5464 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5467;
                if g.should_yield() { return; }
                continue;
            }
            0x5467 => {
                g.tick(12); g.a = g.read8(0xD42E);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x546D;
                if g.should_yield() { return; }
                continue;
            }
            0x546D => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x54A3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5472;
                if g.should_yield() { return; }
                continue;
            }
            0x5472 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x10; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5477); g.pc = 0x3DDB; return;
            }
            0x5477 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(8); g.a = 0x40;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC206, g.a);
                g.tick(12); g.write8(0xCD3B, g.a);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5495 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5498;
                if g.should_yield() { return; }
                continue;
            }
            0x5498 => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x549D;
                if g.should_yield() { return; }
                continue;
            }
            0x549D => {
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x54A3 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(16); g.push16(0x54AD); g.pc = 0x2233; return;
            }
            0x54AD => {
                g.tick(8); g.c = 0x1F;
                g.tick(8); g.a = 0xD6;
                g.tick(16); g.push16(0x54B4); g.pc = 0x2211; return;
            }
            0x54B4 => {
                g.tick(8); g.b = 0x1E;
                g.tick(12); g.set_hl(0x616D);
                g.tick(16); g.push16(0x54BC); g.pc = 0x3E84; return;
            }
            0x54BC => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC102, g.a);
                g.tick(8); g.c = 0x78;
                g.tick(16); g.push16(0x54C5); g.pc = 0x372F; return;
            }
            0x54C5 => {
                g.tick(8); g.b = 0x9C;
                g.tick(16); g.push16(0x54CA); g.pc = 0x16A4; return;
            }
            0x54CA => {
                g.tick(12); g.set_hl(0xC468);
                g.tick(12); g.set_bc(0x0078);
                g.tick(8); g.a = 0x14;
                g.tick(16); g.push16(0x54D5); g.pc = 0x166E; return;
            }
            0x54D5 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x54DC); g.pc = 0x3DDB; return;
            }
            0x54DC => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x54E7); g.pc = 0x3061; return;
            }
            0x54E7 => {
                g.tick(8); g.a = 0x58;
                g.tick(12); g.write8(0xCD3E, g.a);
                g.tick(12); g.set_hl(0xD525);
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = 0xA9;
                g.tick(16); g.push16(0x54F9); g.pc = 0x3736; return;
            }
            0x54F9 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(8); g.d = 0x00;
                g.tick(8); g.e = 0x08;
                g.pc = 0x5502;
                if g.should_yield() { return; }
            }
            0x5502 => {
                g.tick(12); g.set_hl(0x0002);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD525, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD526, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x5513); g.pc = 0x0BD7; return;
            }
            0x5513 => {
                g.tick(16); g.push16(0x5516); g.pc = 0x5561; return;
            }
            0x5516 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.b = 0x10;
                g.pc = 0x5519;
                if g.should_yield() { return; }
            }
            0x5519 => {
                g.tick(16); g.push16(0x551C); g.pc = 0x554A; return;
            }
            0x551C => {
                g.tick(8); g.c = 0x08;
                g.pc = 0x551E;
                if g.should_yield() { return; }
            }
            0x551E => {
                g.tick(16); g.push16(0x5521); g.pc = 0x5584; return;
            }
            0x5521 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x551E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5524;
                if g.should_yield() { return; }
                continue;
            }
            0x5524 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5519;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5528;
                if g.should_yield() { return; }
                continue;
            }
            0x5528 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5502;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x552C;
                if g.should_yield() { return; }
                continue;
            }
            0x552C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF4A, g.a);
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(16); g.push16(0x5534); g.pc = 0x559C; return;
            }
            0x5534 => {
                g.tick(8); g.a = 0x90;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5545); g.pc = 0x07D7; return;
            }
            0x5545 => {
                g.tick(12); g.set_hl(0xD3AD);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x554A => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0xC311);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_de(0x0004);
                g.pc = 0x5558;
                if g.should_yield() { return; }
            }
            0x5558 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5558;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x555E;
                if g.should_yield() { return; }
                continue;
            }
            0x555E => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5561 => {
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(8); g.alu_sub(0x10);
                g.tick(12); g.write8(0xCD3E, g.a);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x64;
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.set_de(0x557C);
                g.tick(16); g.push16(0x557B); g.pc = 0x3A84; return;
            }
            0x557B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5584 => {
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(8); g.l = 0x50;
                g.tick(16); g.push16(0x558A); g.pc = 0x558E; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_07_558a(g: &mut Gb) {
    loop {
        match g.pc {
            0x558A => {
                g.tick(8); g.h = 0x00;
                g.tick(8); g.l = 0x80;
                g.pc = 0x558E;
                if g.should_yield() { return; }
            }
            0x558E => {
                g.tick(8); g.a = g.read8(0xFF44);
                g.tick(4); let v_t = g.l; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x558E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5593;
                if g.should_yield() { return; }
                continue;
            }
            0x5593 => {
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.write8(0xFF43, g.a);
                g.pc = 0x5596;
                if g.should_yield() { return; }
            }
            0x5596 => {
                g.tick(8); g.a = g.read8(0xFF44);
                g.tick(4); let v_t = g.h; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5596;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x559B;
                if g.should_yield() { return; }
                continue;
            }
            0x559B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x559C => {
                g.tick(12); g.set_hl(0xCC5B);
                g.tick(12); g.set_bc(0x00B4);
                g.tick(8); g.a = 0x14;
                g.tick(16); g.push16(0x55A7); g.pc = 0x166E; return;
            }
            0x55A7 => {
                g.tick(12); g.set_hl(0x9940);
                g.tick(12); g.set_de(0xCC5B);
                g.tick(12); g.set_bc(0x000C);
                g.tick(16); g.push16(0x55B3); g.pc = 0x15FE; return;
            }
            0x55B3 => {
                g.tick(12); g.set_hl(0xC754);
                g.tick(8); g.a = 0x0D;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xA9;
                g.tick(16); g.push16(0x55C1); g.pc = 0x2238; return;
            }
            0x55C1 => {
                g.tick(8); g.c = 0x78;
                g.tick(16); g.push16(0x55C6); g.pc = 0x372F; return;
            }
            0x55C6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5642 => {
                g.tick(16); g.push16(0x5645); g.pc = 0x3C29; return;
            }
            0x5645 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5650 => {
                g.tick(12); g.set_bc(0x6619);
                g.tick(16); g.push16(0x5656); g.pc = 0x3E59; return;
            }
            0x5656 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5662;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5658;
                if g.should_yield() { return; }
                continue;
            }
            0x5658 => {
                g.tick(8); g.a = 0x45;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x5662); g.pc = 0x3EB4; return;
            }
            0x5662 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5691 => {
                g.tick(16); g.push16(0x5694); g.pc = 0x3C29; return;
            }
            0x5694 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56E7 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x56FC => {
                g.tick(8); g.a = 0x24;
                g.tick(16); g.push16(0x5701); g.pc = 0x118B; return;
            }
            0x5701 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5746 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x574C => {
                g.tick(12); g.a = g.read8(0xD7BC);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5776;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5753;
                if g.should_yield() { return; }
                continue;
            }
            0x5753 => {
                g.tick(12); g.set_hl(0x577F);
                g.tick(16); g.push16(0x5759); g.pc = 0x3C36; return;
            }
            0x5759 => {
                g.tick(12); g.set_bc(0xE501);
                g.tick(16); g.push16(0x575F); g.pc = 0x3E3F; return;
            }
            0x575F => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x576E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5761;
                if g.should_yield() { return; }
                continue;
            }
            0x5761 => {
                g.tick(12); g.set_hl(0x5784);
                g.tick(16); g.push16(0x5767); g.pc = 0x3C36; return;
            }
            0x5767 => {
                g.tick(12); g.set_hl(0xD7BC);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x577C;
                if g.should_yield() { return; }
                continue;
            }
            0x576E => {
                g.tick(12); g.set_hl(0x578F);
                g.tick(16); g.push16(0x5774); g.pc = 0x3C36; return;
            }
            0x5774 => {
                g.tick(12);
                g.pc = 0x577C;
                if g.should_yield() { return; }
                continue;
            }
            0x5776 => {
                g.tick(12); g.set_hl(0x578A);
                g.tick(16); g.push16(0x577C); g.pc = 0x3C36; return;
            }
            0x577C => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x57BA => {
                g.tick(8); g.a = 0x0D;
                g.tick(12); g.write8(0xD364, g.a);
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x57F7 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x5804 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(8); g.a = 0x54;
                g.tick(16); g.push16(0x580E); g.pc = 0x3EB4; return;
            }
            0x580E => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_07_583d(g: &mut Gb) {
    loop {
        match g.pc {
            0x583D => {
                g.tick(16); g.push16(0x5840); g.pc = 0x3C29; return;
            }
            0x5840 => {
                g.tick(12); g.a = g.read8(0xD661);
                g.tick(12); g.set_hl(0x5849);
                g.tick(16);
                g.pc = 0x3D93;
                return;
            }
            0x584D => {
                g.tick(8); g.a = 0x40;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(16);
                g.pc = 0x3415;
                return;
            }
            0x585A => {
                g.tick(12); g.a = g.read8(0xD727);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5860;
                if g.should_yield() { return; }
                continue;
            }
            0x5860 => {
                g.tick(12); g.set_hl(0x5899);
                g.tick(16); g.push16(0x5866); g.pc = 0x34BC; return;
            }
            0x5866 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5867;
                if g.should_yield() { return; }
                continue;
            }
            0x5867 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.b = 0x16;
                g.tick(12); g.set_hl(0x653A);
                g.tick(16); g.push16(0x5877); g.pc = 0x3E84; return;
            }
            0x5877 => {
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x588C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x587C;
                if g.should_yield() { return; }
                continue;
            }
            0x587C => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x5883); g.pc = 0x2817; return;
            }
            0x5883 => {
                g.tick(16); g.push16(0x5886); g.pc = 0x584D; return;
            }
            0x5886 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD661, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x588C => {
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x5893); g.pc = 0x2817; return;
            }
            0x5893 => {
                g.tick(12); g.set_hl(0xD727);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x589E => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x58A3;
                if g.should_yield() { return; }
                continue;
            }
            0x58A3 => {
                g.tick(16); g.push16(0x58A6); g.pc = 0x3DDB; return;
            }
            0x58A6 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xD661, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58B5 => {
                g.tick(12); g.a = g.read8(0xD727);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58E8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58BC;
                if g.should_yield() { return; }
                continue;
            }
            0x58BC => {
                g.tick(8); g.b = 0x16;
                g.tick(12); g.set_hl(0x653A);
                g.tick(16); g.push16(0x58C4); g.pc = 0x3E84; return;
            }
            0x58C4 => {
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58DA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58C9;
                if g.should_yield() { return; }
                continue;
            }
            0x58C9 => {
                g.tick(12); g.set_hl(0x58F1);
                g.tick(16); g.push16(0x58CF); g.pc = 0x3C36; return;
            }
            0x58CF => {
                g.tick(16); g.push16(0x58D2); g.pc = 0x584D; return;
            }
            0x58D2 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD661, g.a);
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x58DA => {
                g.tick(12); g.set_hl(0x58F6);
                g.tick(16); g.push16(0x58E0); g.pc = 0x3C36; return;
            }
            0x58E0 => {
                g.tick(12); g.set_hl(0xD727);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x58E8 => {
                g.tick(12); g.set_hl(0x5900);
                g.tick(16); g.push16(0x58EE); g.pc = 0x3C36; return;
            }
            0x58EE => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5947 => {
                g.tick(16); g.push16(0x594A); g.pc = 0x3C29; return;
            }
            0x594A => {
                g.tick(12); g.set_hl(0x5954);
                g.tick(12); g.a = g.read8(0xD635);
                g.tick(16); g.push16(0x5953); g.pc = 0x3D93; return;
            }
            0x5953 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5958 => {
                g.tick(12); g.a = g.read8(0xD727);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x595E;
                if g.should_yield() { return; }
                continue;
            }
            0x595E => {
                g.tick(12); g.set_hl(0x5996);
                g.tick(16); g.push16(0x5964); g.pc = 0x34BC; return;
            }
            0x5964 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5965;
                if g.should_yield() { return; }
                continue;
            }
            0x5965 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.b = 0x16;
                g.tick(12); g.set_hl(0x653A);
                g.tick(16); g.push16(0x5975); g.pc = 0x3E84; return;
            }
            0x5975 => {
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x598A;
                    return;
                }
                g.tick(8);
                g.pc = 0x597A;
                if g.should_yield() { return; }
                continue;
            }
            0x597A => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x5981); g.pc = 0x2817; return;
            }
            0x5981 => {
                g.tick(16); g.push16(0x5984); g.pc = 0x59AB; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

