// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x06 (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_06_588a(g: &mut Gb) {
    loop {
        match g.pc {
            0x588A => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(3, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x588F;
                if g.should_yield() { return; }
                continue;
            }
            0x588F => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD629, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x589F => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58DE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58A5;
                if g.should_yield() { return; }
                continue;
            }
            0x58A5 => {
                g.tick(12); g.set_hl(0x58DF);
                g.tick(16); g.push16(0x58AB); g.pc = 0x34BC; return;
            }
            0x58AB => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x58DE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58AD;
                if g.should_yield() { return; }
                continue;
            }
            0x58AD => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(12); g.write8(0xCF0D, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x58BA); g.pc = 0x2817; return;
            }
            0x58BA => {
                g.tick(12); g.a = g.read8(0xD802);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58CB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58C1;
                if g.should_yield() { return; }
                continue;
            }
            0x58C1 => {
                g.tick(8); g.b = 0x3F;
                g.tick(8); g.a = 0x1C;
                g.tick(16); g.push16(0x58C8); g.pc = 0x3EB4; return;
            }
            0x58C8 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x58CB;
                if g.should_yield() { return; }
                continue;
            }
            0x58CB => {
                g.tick(8); g.a = 0x40;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(16); g.push16(0x58D8); g.pc = 0x3415; return;
            }
            0x58D8 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD629, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58DE => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58E2 => {
                g.tick(12); g.set_hl(0x58DF);
                g.tick(16); g.push16(0x58E8); g.pc = 0x34BC; return;
            }
            0x58E8 => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x58E9;
                if g.should_yield() { return; }
                continue;
            }
            0x58E9 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD629, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58EF => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x40;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(12); g.write8(0xCCD4, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(16); g.push16(0x5904); g.pc = 0x3415; return;
            }
            0x5904 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD629, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x590A => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x590F;
                if g.should_yield() { return; }
                continue;
            }
            0x590F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD629, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x591B => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5920;
                if g.should_yield() { return; }
                continue;
            }
            0x5920 => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x5925); g.pc = 0x372F; return;
            }
            0x5925 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD629, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x594D => {
                g.tick(12); g.a = g.read8(0xD802);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x595C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5954;
                if g.should_yield() { return; }
                continue;
            }
            0x5954 => {
                g.tick(12); g.set_hl(0x5965);
                g.tick(16); g.push16(0x595A); g.pc = 0x3C36; return;
            }
            0x595A => {
                g.tick(12);
                g.pc = 0x5962;
                if g.should_yield() { return; }
                continue;
            }
            0x595C => {
                g.tick(12); g.set_hl(0x596A);
                g.tick(16); g.push16(0x5962); g.pc = 0x3C36; return;
            }
            0x5962 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5970 => {
                g.tick(12); g.a = g.read8(0xD802);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59B4;
                    return;
                }
                g.tick(8);
                g.pc = 0x5977;
                if g.should_yield() { return; }
                continue;
            }
            0x5977 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x0C);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5986;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x597E;
                if g.should_yield() { return; }
                continue;
            }
            0x597E => {
                g.tick(12); g.set_hl(0x59BD);
                g.tick(16); g.push16(0x5984); g.pc = 0x34BC; return;
            }
            0x5984 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x598E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5986;
                if g.should_yield() { return; }
                continue;
            }
            0x5986 => {
                g.tick(12); g.set_hl(0x59C2);
                g.tick(16); g.push16(0x598C); g.pc = 0x3C36; return;
            }
            0x598C => {
                g.tick(12);
                g.pc = 0x59BA;
                return;
            }
            0x598E => {
                g.tick(12); g.set_hl(0x59C7);
                g.tick(16); g.push16(0x5994); g.pc = 0x3C36; return;
            }
            0x5994 => {
                g.tick(8); g.b = 0x3F;
                g.tick(8); g.a = 0x1C;
                g.tick(16); g.push16(0x599B); g.pc = 0x3EB4; return;
            }
            0x599B => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59A7;
                    return;
                }
                g.tick(8);
                g.pc = 0x599F;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_06_599f(g: &mut Gb) {
    loop {
        match g.pc {
            0x599F => {
                g.tick(12); g.set_hl(0x59D1);
                g.tick(16); g.push16(0x59A5); g.pc = 0x3C36; return;
            }
            0x59A5 => {
                g.tick(12);
                g.pc = 0x59BA;
                if g.should_yield() { return; }
                continue;
            }
            0x59A7 => {
                g.tick(12); g.set_hl(0x59CC);
                g.tick(16); g.push16(0x59AD); g.pc = 0x3C36; return;
            }
            0x59AD => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD629, g.a);
                g.tick(12);
                g.pc = 0x59BA;
                if g.should_yield() { return; }
                continue;
            }
            0x59B4 => {
                g.tick(12); g.set_hl(0x59D6);
                g.tick(16); g.push16(0x59BA); g.pc = 0x3C36; return;
            }
            0x59BA => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x59E5 => {
                g.tick(8); g.a = 0x6A;
                g.tick(16); g.push16(0x59EA); g.pc = 0x118B; return;
            }
            0x59EA => {
                g.tick(16); g.push16(0x59ED); g.pc = 0x373E; return;
            }
            0x59ED => {
                g.tick(12); g.set_hl(0x59F1);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59FC => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5A8A);
                g.tick(16); g.push16(0x5A04); g.pc = 0x3E84; return;
            }
            0x5A04 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5A08 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5A96);
                g.tick(16); g.push16(0x5A10); g.pc = 0x3E84; return;
            }
            0x5A10 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5A38 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5A0F);
                g.tick(16); g.push16(0x5A40); g.pc = 0x3E84; return;
            }
            0x5A40 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5A43 => {
                g.tick(16); g.push16(0x5A46); g.pc = 0x3C29; return;
            }
            0x5A46 => {
                g.tick(12); g.set_hl(0x5A50);
                g.tick(12); g.a = g.read8(0xD640);
                g.tick(16); g.push16(0x5A4F); g.pc = 0x3D93; return;
            }
            0x5A4F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A52 => {
                g.tick(12); g.set_hl(0xD77D);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD815);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A98 => {
                g.tick(12); g.a = g.read8(0xD776);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5AC2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5A9F;
                if g.should_yield() { return; }
                continue;
            }
            0x5A9F => {
                g.tick(12); g.set_hl(0x5ACB);
                g.tick(16); g.push16(0x5AA5); g.pc = 0x3C36; return;
            }
            0x5AA5 => {
                g.tick(12); g.set_bc(0xF101);
                g.tick(16); g.push16(0x5AAB); g.pc = 0x3E3F; return;
            }
            0x5AAB => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5AB5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5AAD;
                if g.should_yield() { return; }
                continue;
            }
            0x5AAD => {
                g.tick(12); g.set_hl(0x5ADB);
                g.tick(16); g.push16(0x5AB3); g.pc = 0x3C36; return;
            }
            0x5AB3 => {
                g.tick(12);
                g.pc = 0x5AC8;
                if g.should_yield() { return; }
                continue;
            }
            0x5AB5 => {
                g.tick(12); g.set_hl(0x5AD0);
                g.tick(16); g.push16(0x5ABB); g.pc = 0x3C36; return;
            }
            0x5ABB => {
                g.tick(12); g.set_hl(0xD776);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x5AC8;
                if g.should_yield() { return; }
                continue;
            }
            0x5AC2 => {
                g.tick(12); g.set_hl(0x5AD6);
                g.tick(16); g.push16(0x5AC8); g.pc = 0x3C36; return;
            }
            0x5AC8 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5AEA => {
                g.tick(8); g.a = 0x6F;
                g.tick(16); g.push16(0x5AEF); g.pc = 0x118B; return;
            }
            0x5AEF => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5AFD => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5AC6);
                g.tick(16); g.push16(0x5B05); g.pc = 0x3E84; return;
            }
            0x5B05 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5B2B => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x5C3B => {
                g.tick(16); g.push16(0x5C3E); g.pc = 0x3C29; return;
            }
            0x5C3E => {
                g.tick(12); g.set_hl(0x5C46);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x5C45); g.pc = 0x3D93; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_06_5c45(g: &mut Gb) {
    loop {
        match g.pc {
            0x5C45 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5C4A => {
                g.tick(12); g.set_hl(0xD749);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD5F2, g.a);
                g.pc = 0x5C54;
                if g.should_yield() { return; }
            }
            0x5C54 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5C5C => {
                g.tick(12); g.a = g.read8(0xD749);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C97;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C63;
                if g.should_yield() { return; }
                continue;
            }
            0x5C63 => {
                g.tick(12); g.a = g.read8(0xD74A);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C72;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C6A;
                if g.should_yield() { return; }
                continue;
            }
            0x5C6A => {
                g.tick(12); g.set_hl(0x5CA8);
                g.tick(16); g.push16(0x5C70); g.pc = 0x3C36; return;
            }
            0x5C70 => {
                g.tick(12);
                g.pc = 0x5CA5;
                if g.should_yield() { return; }
                continue;
            }
            0x5C72 => {
                g.tick(12); g.set_hl(0x5CAD);
                g.tick(16); g.push16(0x5C78); g.pc = 0x3C36; return;
            }
            0x5C78 => {
                g.tick(12); g.set_bc(0x0501);
                g.tick(16); g.push16(0x5C7E); g.pc = 0x3E3F; return;
            }
            0x5C7E => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5C9F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C80;
                if g.should_yield() { return; }
                continue;
            }
            0x5C80 => {
                g.tick(8); g.a = 0x2A;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x5C8A); g.pc = 0x3EB4; return;
            }
            0x5C8A => {
                g.tick(12); g.set_hl(0x5CB2);
                g.tick(16); g.push16(0x5C90); g.pc = 0x3C36; return;
            }
            0x5C90 => {
                g.tick(12); g.set_hl(0xD749);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x5CA5;
                if g.should_yield() { return; }
                continue;
            }
            0x5C97 => {
                g.tick(12); g.set_hl(0x5CBD);
                g.tick(16); g.push16(0x5C9D); g.pc = 0x3C36; return;
            }
            0x5C9D => {
                g.tick(12);
                g.pc = 0x5CA5;
                if g.should_yield() { return; }
                continue;
            }
            0x5C9F => {
                g.tick(12); g.set_hl(0x5CB8);
                g.tick(16); g.push16(0x5CA5); g.pc = 0x3C36; return;
            }
            0x5CA5 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5D11 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x5D51 => {
                g.tick(16); g.push16(0x5D54); g.pc = 0x2156; return;
            }
            0x5D54 => {
                g.tick(16); g.push16(0x5D57); g.pc = 0x3C29; return;
            }
            0x5D57 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5D5F;
                if g.should_yield() { return; }
                continue;
            }
            0x5D5F => {
                g.tick(12); g.set_hl(0xD868);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD733);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(1, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5D6C;
                if g.should_yield() { return; }
                continue;
            }
            0x5D6C => {
                g.tick(12); g.set_hl(0xD862);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E15 => {
                g.tick(16); g.push16(0x5E18); g.pc = 0x5E2B; return;
            }
            0x5E18 => {
                g.tick(16); g.push16(0x5E1B); g.pc = 0x3C29; return;
            }
            0x5E1B => {
                g.tick(12); g.set_hl(0x5EB8);
                g.tick(12); g.set_de(0x5EA4);
                g.tick(12); g.a = g.read8(0xD644);
                g.tick(16); g.push16(0x5E27); g.pc = 0x30FC; return;
            }
            0x5E27 => {
                g.tick(12); g.write8(0xD644, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E2B => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5E33;
                if g.should_yield() { return; }
                continue;
            }
            0x5E33 => {
                g.tick(12); g.set_hl(0x5E62);
                g.tick(16); g.push16(0x5E39); g.pc = 0x5E67; return;
            }
            0x5E39 => {
                g.tick(16); g.push16(0x5E3C); g.pc = 0x5E93; return;
            }
            0x5E3C => {
                g.tick(12); g.a = g.read8(0xD829);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E52;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E43;
                if g.should_yield() { return; }
                continue;
            }
            0x5E43 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x54;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0602);
                g.tick(8); g.a = 0x17;
                g.tick(16); g.push16(0x5E51); g.pc = 0x3EB4; return;
            }
            0x5E51 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x5E52;
                if g.should_yield() { return; }
            }
            0x5E52 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5E55;
                if g.should_yield() { return; }
                continue;
            }
            0x5E55 => {
                g.tick(8); g.a = 0x54;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0406);
                g.tick(8); g.a = 0x17;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x5E67 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD73E);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFE0, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x5E73;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_06_5e73(g: &mut Gb) {
    loop {
        match g.pc {
            0x5E73 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E8F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E78;
                if g.should_yield() { return; }
                continue;
            }
            0x5E78 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xFFE0);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E84;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E81;
                if g.should_yield() { return; }
                continue;
            }
            0x5E81 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x5E73;
                if g.should_yield() { return; }
                continue;
            }
            0x5E84 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E73;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E88;
                if g.should_yield() { return; }
                continue;
            }
            0x5E88 => {
                g.tick(12); g.set_hl(0xD73E);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E8F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFE0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E93 => {
                g.tick(12); g.set_hl(0xD829);
                g.tick(8); g.a = g.read8(0xFFE0);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5E9A;
                if g.should_yield() { return; }
                continue;
            }
            0x5E9A => {
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EA1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E9E;
                if g.should_yield() { return; }
                continue;
            }
            0x5E9E => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EA1 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EDE => {
                g.tick(12); g.set_hl(0x5EEA);
                g.tick(12); g.set_de(0x5EEF);
                g.tick(16); g.push16(0x5EE7); g.pc = 0x6339; return;
            }
            0x5EE7 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5EF5 => {
                g.tick(12); g.set_hl(0x5EB8);
                g.tick(16); g.push16(0x5EFB); g.pc = 0x3168; return;
            }
            0x5EFB => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5F0E => {
                g.tick(12); g.set_hl(0x5EC4);
                g.tick(16); g.push16(0x5F14); g.pc = 0x3168; return;
            }
            0x5F14 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5F27 => {
                g.tick(12); g.set_hl(0x5ED0);
                g.tick(16); g.push16(0x5F2D); g.pc = 0x3168; return;
            }
            0x5F2D => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6041 => {
                g.tick(16); g.push16(0x6044); g.pc = 0x6057; return;
            }
            0x6044 => {
                g.tick(16); g.push16(0x6047); g.pc = 0x3C29; return;
            }
            0x6047 => {
                g.tick(12); g.set_hl(0x60DC);
                g.tick(12); g.set_de(0x60C0);
                g.tick(12); g.a = g.read8(0xD645);
                g.tick(16); g.push16(0x6053); g.pc = 0x30FC; return;
            }
            0x6053 => {
                g.tick(12); g.write8(0xD645, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6057 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x605F;
                if g.should_yield() { return; }
                continue;
            }
            0x605F => {
                g.tick(12); g.set_hl(0x60A1);
                g.tick(16); g.push16(0x6065); g.pc = 0x5E67; return;
            }
            0x6065 => {
                g.tick(16); g.push16(0x6068); g.pc = 0x60A8; return;
            }
            0x6068 => {
                g.tick(12); g.a = g.read8(0xD82B);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x607E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x606F;
                if g.should_yield() { return; }
                continue;
            }
            0x606F => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x5F;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0203);
                g.tick(8); g.a = 0x17;
                g.tick(16); g.push16(0x607D); g.pc = 0x3EB4; return;
            }
            0x607D => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x607E;
                if g.should_yield() { return; }
            }
            0x607E => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6091;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6082;
                if g.should_yield() { return; }
                continue;
            }
            0x6082 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x5F;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0603);
                g.tick(8); g.a = 0x17;
                g.tick(16); g.push16(0x6090); g.pc = 0x3EB4; return;
            }
            0x6090 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x6091;
                if g.should_yield() { return; }
            }
            0x6091 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6094;
                if g.should_yield() { return; }
                continue;
            }
            0x6094 => {
                g.tick(8); g.a = 0x5F;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0507);
                g.tick(8); g.a = 0x17;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x60A8 => {
                g.tick(12); g.set_hl(0xD82B);
                g.tick(8); g.a = g.read8(0xFFE0);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x60AF;
                if g.should_yield() { return; }
                continue;
            }
            0x60AF => {
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60B6;
                    return;
                }
                g.tick(8);
                g.pc = 0x60B3;
                if g.should_yield() { return; }
                continue;
            }
            0x60B3 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_06_60b6(g: &mut Gb) {
    loop {
        match g.pc {
            0x60B6 => {
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60BD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60BA;
                if g.should_yield() { return; }
                continue;
            }
            0x60BA => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x60BD => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x610E => {
                g.tick(12); g.set_hl(0x611A);
                g.tick(12); g.set_de(0x611F);
                g.tick(16); g.push16(0x6117); g.pc = 0x6339; return;
            }
            0x6117 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6125 => {
                g.tick(12); g.set_hl(0x60DC);
                g.tick(16); g.push16(0x612B); g.pc = 0x3168; return;
            }
            0x612B => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x613E => {
                g.tick(12); g.set_hl(0x60E8);
                g.tick(16); g.push16(0x6144); g.pc = 0x3168; return;
            }
            0x6144 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6157 => {
                g.tick(12); g.set_hl(0x60F4);
                g.tick(16); g.push16(0x615D); g.pc = 0x3168; return;
            }
            0x615D => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6170 => {
                g.tick(12); g.set_hl(0x6100);
                g.tick(16); g.push16(0x6176); g.pc = 0x3168; return;
            }
            0x6176 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x62B3 => {
                g.tick(16); g.push16(0x62B6); g.pc = 0x62C9; return;
            }
            0x62B6 => {
                g.tick(16); g.push16(0x62B9); g.pc = 0x3C29; return;
            }
            0x62B9 => {
                g.tick(12); g.set_hl(0x6314);
                g.tick(12); g.set_de(0x62FA);
                g.tick(12); g.a = g.read8(0xD646);
                g.tick(16); g.push16(0x62C5); g.pc = 0x30FC; return;
            }
            0x62C5 => {
                g.tick(12); g.write8(0xD646, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x62C9 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x62D1;
                if g.should_yield() { return; }
                continue;
            }
            0x62D1 => {
                g.tick(12); g.set_hl(0x62ED);
                g.tick(16); g.push16(0x62D7); g.pc = 0x5E67; return;
            }
            0x62D7 => {
                g.tick(16); g.push16(0x62DA); g.pc = 0x62F0; return;
            }
            0x62DA => {
                g.tick(12); g.a = g.read8(0xD82D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x62E0;
                if g.should_yield() { return; }
                continue;
            }
            0x62E0 => {
                g.tick(8); g.a = 0x5F;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0602);
                g.tick(8); g.a = 0x17;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x62F0 => {
                g.tick(8); g.a = g.read8(0xFFE0);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x62F4;
                if g.should_yield() { return; }
                continue;
            }
            0x62F4 => {
                g.tick(12); g.set_hl(0xD82D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6339 => {
                g.tick(12); g.a = g.read8(0xD837);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6342;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6340;
                if g.should_yield() { return; }
                continue;
            }
            0x6340 => {
                g.tick(12);
                g.pc = 0x6344;
                if g.should_yield() { return; }
                continue;
            }
            0x6342 => {
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.pc = 0x6344;
                if g.should_yield() { return; }
            }
            0x6344 => {
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x6348 => {
                g.tick(12); g.set_hl(0x6354);
                g.tick(12); g.set_de(0x6359);
                g.tick(16); g.push16(0x6351); g.pc = 0x6339; return;
            }
            0x6351 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x635F => {
                g.tick(12); g.set_hl(0x636B);
                g.tick(12); g.set_de(0x6370);
                g.tick(16); g.push16(0x6368); g.pc = 0x6339; return;
            }
            0x6368 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6376 => {
                g.tick(12); g.set_hl(0x6382);
                g.tick(12); g.set_de(0x6387);
                g.tick(16); g.push16(0x637F); g.pc = 0x6339; return;
            }
            0x637F => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x638D => {
                g.tick(12); g.set_hl(0x6399);
                g.tick(12); g.set_de(0x639E);
                g.tick(16); g.push16(0x6396); g.pc = 0x6339; return;
            }
            0x6396 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_06_63a4(g: &mut Gb) {
    loop {
        match g.pc {
            0x63A4 => {
                g.tick(12); g.set_hl(0x63B0);
                g.tick(12); g.set_de(0x63B5);
                g.tick(16); g.push16(0x63AD); g.pc = 0x6339; return;
            }
            0x63AD => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x63BB => {
                g.tick(12); g.set_hl(0x6314);
                g.tick(16); g.push16(0x63C1); g.pc = 0x3168; return;
            }
            0x63C1 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x63D4 => {
                g.tick(12); g.set_hl(0x6320);
                g.tick(16); g.push16(0x63DA); g.pc = 0x3168; return;
            }
            0x63DA => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x63ED => {
                g.tick(12); g.set_hl(0x632C);
                g.tick(16); g.push16(0x63F3); g.pc = 0x3168; return;
            }
            0x63F3 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x64EA => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x64F2); g.pc = 0x6785; return;
            }
            0x64F2 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6510;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x64F4;
                if g.should_yield() { return; }
                continue;
            }
            0x64F4 => {
                g.tick(8); g.a = 0xFC;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.set_hl(0xD735);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(8); g.a = 0x80;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC102, g.a);
                g.tick(16); g.push16(0x650F); g.pc = 0x3415; return;
            }
            0x650F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6510 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD3A, g.a);
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(12); g.set_hl(0xD735);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6527 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD735);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF17, g.a);
                g.tick(12); g.write8(0xCF10, g.a);
                g.tick(12); g.write8(0xCC57, g.a);
                g.tick(12); g.write8(0xCD3A, g.a);
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6556 => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_sub(0x0A);
                g.tick(12); g.write8(0xCCA1, g.a);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x657F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6560;
                if g.should_yield() { return; }
                continue;
            }
            0x6560 => {
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0xCC97);
                g.tick(8); g.a = 0x80;
                g.tick(16); g.push16(0x656B); g.pc = 0x166E; return;
            }
            0x656B => {
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(12); g.a = g.read8(0xCF13);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(12); g.set_de(0xCC97);
                g.tick(16); g.push16(0x6578); g.pc = 0x363D; return;
            }
            0x6578 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF10, g.a);
                g.tick(12);
                g.pc = 0x6584;
                if g.should_yield() { return; }
                continue;
            }
            0x657F => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCF10, g.a);
                g.pc = 0x6584;
                if g.should_yield() { return; }
            }
            0x6584 => {
                g.tick(8); g.a = 0x02;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.a = 0xE1;
                g.tick(16); g.push16(0x658C); g.pc = 0x2211; return;
            }
            0x658C => {
                g.tick(12); g.set_hl(0xD732);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xFC;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6597 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x659D;
                if g.should_yield() { return; }
                continue;
            }
            0x659D => {
                g.tick(12); g.a = g.read8(0xCCA1);
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(8); g.write8(0xFF95, g.a);
                g.tick(8); g.a = 0x23;
                g.tick(16); g.push16(0x65AA); g.pc = 0x3EB4; return;
            }
            0x65AA => {
                g.tick(16); g.push16(0x65AD); g.pc = 0x3415; return;
            }
            0x65AD => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCF10, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x65B3 => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x65B8;
                if g.should_yield() { return; }
                continue;
            }
            0x65B8 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD3B, g.a);
                g.tick(12); g.a = g.read8(0xCF13);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCF17, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC206, g.a);
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(12); g.set_de(0x65FB);
                g.tick(16); g.push16(0x65D1); g.pc = 0x3509; return;
            }
            0x65D1 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(12); g.set_hl(0xCC97);
                g.tick(12); g.set_de(0x65EE);
                g.tick(16); g.push16(0x65DE); g.pc = 0x3509; return;
            }
            0x65DE => {
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xCF10, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6606 => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x660B;
                if g.should_yield() { return; }
                continue;
            }
            0x660B => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x6615); g.pc = 0x3EB4; return;
            }
            0x6615 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x30EA;
                return;
            }
            0x6626 => {
                g.tick(8); g.a = 0x02;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.a = 0xE1;
                g.tick(16); g.push16(0x662E); g.pc = 0x2211; return;
            }
            0x662E => {
                g.tick(12); g.a = g.read8(0xCF13);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCF17, g.a);
                g.tick(16); g.push16(0x6639); g.pc = 0x3415; return;
            }
            0x6639 => {
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(12); g.set_de(0x6661);
                g.tick(16); g.push16(0x6642); g.pc = 0x3509; return;
            }
            0x6642 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD12E, g.a);
                g.tick(16); g.push16(0x664D); g.pc = 0x66E5; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_06_664d(g: &mut Gb) {
    loop {
        match g.pc {
            0x664D => {
                g.tick(12); g.set_hl(0xCC97);
                g.tick(12); g.set_de(0x666A);
                g.tick(16); g.push16(0x6656); g.pc = 0x3509; return;
            }
            0x6656 => {
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF10, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6673 => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6678;
                if g.should_yield() { return; }
                continue;
            }
            0x6678 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x30EA;
                return;
            }
            0x6689 => {
                g.tick(8); g.a = 0x02;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.a = 0xE1;
                g.tick(16); g.push16(0x6691); g.pc = 0x2211; return;
            }
            0x6691 => {
                g.tick(12); g.a = g.read8(0xCF13);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCF17, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC206, g.a);
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(12); g.set_de(0x66CB);
                g.tick(16); g.push16(0x66A6); g.pc = 0x3509; return;
            }
            0x66A6 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD12E, g.a);
                g.tick(16); g.push16(0x66B2); g.pc = 0x66E5; return;
            }
            0x66B2 => {
                g.tick(12); g.set_hl(0xCC97);
                g.tick(12); g.set_de(0x66D8);
                g.tick(16); g.push16(0x66BB); g.pc = 0x3509; return;
            }
            0x66BB => {
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF10, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x66E5 => {
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_hl(0x672A);
                g.tick(12); g.a = g.read8(0xD12E);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x670B;
                if g.should_yield() { return; }
            }
            0x670B => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6725;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x670F;
                if g.should_yield() { return; }
                continue;
            }
            0x670F => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6726;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6713;
                if g.should_yield() { return; }
                continue;
            }
            0x6713 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.pc = 0x6716;
                if g.should_yield() { return; }
            }
            0x6716 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x671A;
                if g.should_yield() { return; }
                continue;
            }
            0x671A => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(12);
                g.pc = 0x6716;
                if g.should_yield() { return; }
                continue;
            }
            0x6725 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x6726;
                if g.should_yield() { return; }
            }
            0x6726 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x670B;
                if g.should_yield() { return; }
                continue;
            }
            0x6785 => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0x67A8);
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(12); g.set_de(0x0003);
                g.tick(16); g.push16(0x6792); g.pc = 0x3DA7; return;
            }
            0x6792 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x67A6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6795;
                if g.should_yield() { return; }
                continue;
            }
            0x6795 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xC45C);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x679D;
                if g.should_yield() { return; }
            }
            0x679D => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x67A6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x67A1;
                if g.should_yield() { return; }
                continue;
            }
            0x67A1 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x679D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x67A4;
                if g.should_yield() { return; }
                continue;
            }
            0x67A4 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x67A6 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x67F4 => {
                g.tick(12); g.a = g.read8(0xD735);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x67FA;
                if g.should_yield() { return; }
                continue;
            }
            0x67FA => {
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x67FF;
                if g.should_yield() { return; }
                continue;
            }
            0x67FF => {
                g.tick(8); g.a = 0x35;
                g.tick(16); g.push16(0x6804); g.pc = 0x3EB4; return;
            }
            0x6804 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xC45C);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xCFC5);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_hl(0x6851);
                g.pc = 0x6813;
                if g.should_yield() { return; }
            }
            0x6813 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6817;
                if g.should_yield() { return; }
                continue;
            }
            0x6817 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6826;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x681A;
                if g.should_yield() { return; }
                continue;
            }
            0x681A => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6827;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x681E;
                if g.should_yield() { return; }
                continue;
            }
            0x681E => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6828;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6822;
                if g.should_yield() { return; }
                continue;
            }
            0x6822 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12);
                g.pc = 0x682B;
                return;
            }
            0x6826 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x6827;
                if g.should_yield() { return; }
            }
            0x6827 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x6828;
                if g.should_yield() { return; }
            }
            0x6828 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x6813;
                if g.should_yield() { return; }
                continue;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_06_682b(g: &mut Gb) {
    loop {
        match g.pc {
            0x682B => {
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(4); let v_t = g.e; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x682F;
                if g.should_yield() { return; }
                continue;
            }
            0x682F => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.set_hl(0xD735);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x683C); g.pc = 0x3415; return;
            }
            0x683C => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(12); g.write8(0xCCD4, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(16); g.push16(0x684B); g.pc = 0x6872; return;
            }
            0x684B => {
                g.tick(8); g.a = 0xA2;
                g.tick(16); g.push16(0x6850); g.pc = 0x2238; return;
            }
            0x6850 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6872 => {
                g.tick(12); g.set_hl(0x8FF0);
                g.tick(12); g.set_de(0x6893);
                g.tick(12); g.set_bc(0x0601);
                g.tick(16); g.push16(0x687E); g.pc = 0x1636; return;
            }
            0x687E => {
                g.tick(12); g.set_hl(0x689B);
                g.tick(12); g.set_de(0xC390);
                g.tick(12); g.set_bc(0x0008);
                g.tick(16); g.push16(0x688A); g.pc = 0x00B1; return;
            }
            0x688A => {
                g.tick(8); g.a = 0xA0;
                g.tick(12); g.write8(0xC398, g.a);
                g.tick(12); g.write8(0xC39C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

