// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x18 (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_18_442c(g: &mut Gb) {
    loop {
        match g.pc {
            0x442C => {
                g.tick(16); g.push16(0x442F); g.pc = 0x3C29; return;
            }
            0x442F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x44F3 => {
                g.tick(16); g.push16(0x44F6); g.pc = 0x3C29; return;
            }
            0x44F6 => {
                g.tick(12); g.set_hl(0x450A);
                g.tick(12); g.a = g.read8(0xD62A);
                g.tick(16);
                g.pc = 0x3D93;
                return;
            }
            0x44FF => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xD62A, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4510 => {
                g.tick(12); g.a = g.read8(0xD763);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4516;
                if g.should_yield() { return; }
                continue;
            }
            0x4516 => {
                g.tick(12); g.set_hl(0x455A);
                g.tick(16); g.push16(0x451C); g.pc = 0x34BC; return;
            }
            0x451C => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x451D;
                if g.should_yield() { return; }
                continue;
            }
            0x451D => {
                g.tick(16); g.push16(0x4520); g.pc = 0x2233; return;
            }
            0x4520 => {
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0xDE;
                g.tick(16); g.push16(0x4527); g.pc = 0x2211; return;
            }
            0x4527 => {
                g.tick(12); g.set_hl(0xD763);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x01);
                g.tick(8); g.a = 0x08;
                g.tick(8); g.b = 0x00;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4540;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4537;
                if g.should_yield() { return; }
                continue;
            }
            0x4537 => {
                g.tick(12); g.set_hl(0xD763);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.b = 0x0C;
                g.pc = 0x4540;
                if g.should_yield() { return; }
            }
            0x4540 => {
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x454D); g.pc = 0x3488; return;
            }
            0x454D => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4554); g.pc = 0x2817; return;
            }
            0x4554 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.write8(0xFFB3, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x455F => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x44FF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4567;
                if g.should_yield() { return; }
                continue;
            }
            0x4567 => {
                g.tick(8); g.a = 0xF0;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.set_hl(0xD763);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4578); g.pc = 0x2817; return;
            }
            0x4578 => {
                g.tick(12); g.set_de(0x45B1);
                g.tick(12); g.a = g.read8(0xD763);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x458D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4582;
                if g.should_yield() { return; }
                continue;
            }
            0x4582 => {
                g.tick(12); g.set_hl(0x5E22);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x458A); g.pc = 0x3E84; return;
            }
            0x458A => {
                g.tick(12); g.set_de(0x45A8);
                g.pc = 0x458D;
                if g.should_yield() { return; }
            }
            0x458D => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4594); g.pc = 0x363D; return;
            }
            0x4594 => {
                g.tick(16); g.push16(0x4597); g.pc = 0x2233; return;
            }
            0x4597 => {
                g.tick(8); g.b = 0x02;
                g.tick(12); g.set_hl(0x59BD);
                g.tick(16); g.push16(0x459F); g.pc = 0x3E84; return;
            }
            0x459F => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD62A, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x45BA => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x45C0;
                if g.should_yield() { return; }
                continue;
            }
            0x45C0 => {
                g.tick(8); g.a = 0x39;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x45CA); g.pc = 0x3EB4; return;
            }
            0x45CA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(16); g.push16(0x45D1); g.pc = 0x216B; return;
            }
            0x45D1 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD62A, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x45DF => {
                g.tick(12); g.a = g.read8(0xD763);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45EE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x45E6;
                if g.should_yield() { return; }
                continue;
            }
            0x45E6 => {
                g.tick(12); g.set_hl(0x462B);
                g.tick(16); g.push16(0x45EC); g.pc = 0x3C36; return;
            }
            0x45EC => {
                g.tick(12);
                g.pc = 0x4619;
                if g.should_yield() { return; }
                continue;
            }
            0x45EE => {
                g.tick(12); g.set_hl(0x461C);
                g.tick(16); g.push16(0x45F4); g.pc = 0x3C36; return;
            }
            0x45F4 => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x4621);
                g.tick(12); g.set_de(0x4626);
                g.tick(16); g.push16(0x4604); g.pc = 0x32F0; return;
            }
            0x4604 => {
                g.tick(8); g.a = 0xF2;
                g.tick(12); g.write8(0xD058, g.a);
                g.tick(12); g.a = g.read8(0xD714);
                g.tick(8); g.alu_add(0x01);
                g.tick(12); g.write8(0xD05C, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD62A, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.pc = 0x4619;
                if g.should_yield() { return; }
            }
            0x4619 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x46BB => {
                g.tick(16); g.push16(0x46BE); g.pc = 0x3C29; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_18_46be(g: &mut Gb) {
    loop {
        match g.pc {
            0x46BE => {
                g.tick(12); g.set_hl(0x46DC);
                g.tick(12); g.set_de(0x46CE);
                g.tick(12); g.a = g.read8(0xD62B);
                g.tick(16); g.push16(0x46CA); g.pc = 0x30FC; return;
            }
            0x46CA => {
                g.tick(12); g.write8(0xD62B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4702 => {
                g.tick(12); g.set_hl(0x46DC);
                g.tick(16); g.push16(0x4708); g.pc = 0x3168; return;
            }
            0x4708 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x470C => {
                g.tick(12); g.set_hl(0x46E8);
                g.tick(16); g.push16(0x4712); g.pc = 0x3168; return;
            }
            0x4712 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4716 => {
                g.tick(12); g.set_hl(0x46F4);
                g.tick(16); g.push16(0x471C); g.pc = 0x3168; return;
            }
            0x471C => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x47E5 => {
                g.tick(16); g.push16(0x47E8); g.pc = 0x3C29; return;
            }
            0x47E8 => {
                g.tick(12); g.set_hl(0x480A);
                g.tick(12); g.set_de(0x47F8);
                g.tick(12); g.a = g.read8(0xD62C);
                g.tick(16); g.push16(0x47F4); g.pc = 0x30FC; return;
            }
            0x47F4 => {
                g.tick(12); g.write8(0xD62C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4830 => {
                g.tick(12); g.set_hl(0x480A);
                g.tick(16); g.push16(0x4836); g.pc = 0x3168; return;
            }
            0x4836 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x483A => {
                g.tick(12); g.set_hl(0x4816);
                g.tick(16); g.push16(0x4840); g.pc = 0x3168; return;
            }
            0x4840 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4844 => {
                g.tick(12); g.set_hl(0x4822);
                g.tick(16); g.push16(0x484A); g.pc = 0x3168; return;
            }
            0x484A => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4921 => {
                g.tick(16); g.push16(0x4924); g.pc = 0x3C29; return;
            }
            0x4924 => {
                g.tick(12); g.set_hl(0x4998);
                g.tick(12); g.set_de(0x4934);
                g.tick(12); g.a = g.read8(0xD62D);
                g.tick(16); g.push16(0x4930); g.pc = 0x30FC; return;
            }
            0x4930 => {
                g.tick(12); g.write8(0xD62D, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x49CF => {
                g.tick(12); g.set_hl(0x4998);
                g.tick(16); g.push16(0x49D5); g.pc = 0x3168; return;
            }
            0x49D5 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x49E8 => {
                g.tick(12); g.set_hl(0x49A4);
                g.tick(16); g.push16(0x49EE); g.pc = 0x3168; return;
            }
            0x49EE => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4A01 => {
                g.tick(12); g.set_hl(0x49B0);
                g.tick(16); g.push16(0x4A07); g.pc = 0x3168; return;
            }
            0x4A07 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4A1A => {
                g.tick(12); g.set_hl(0x49BC);
                g.tick(16); g.push16(0x4A20); g.pc = 0x3168; return;
            }
            0x4A20 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4ADE => {
                g.tick(16); g.push16(0x4AE1); g.pc = 0x3C29; return;
            }
            0x4AE1 => {
                g.tick(12); g.set_hl(0x4BAE);
                g.tick(12); g.set_de(0x4AFC);
                g.tick(12); g.a = g.read8(0xD62E);
                g.tick(16); g.push16(0x4AED); g.pc = 0x30FC; return;
            }
            0x4AED => {
                g.tick(12); g.write8(0xD62E, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4BD4 => {
                g.tick(12); g.set_hl(0x4BAE);
                g.tick(16); g.push16(0x4BDA); g.pc = 0x3168; return;
            }
            0x4BDA => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4BDE => {
                g.tick(12); g.set_hl(0x4BBA);
                g.tick(16); g.push16(0x4BE4); g.pc = 0x3168; return;
            }
            0x4BE4 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4BE8 => {
                g.tick(12); g.set_hl(0x4BC6);
                g.tick(16); g.push16(0x4BEE); g.pc = 0x3168; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_18_4bee(g: &mut Gb) {
    loop {
        match g.pc {
            0x4BEE => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4CF4 => {
                g.tick(16); g.push16(0x4CF7); g.pc = 0x3C29; return;
            }
            0x4CF7 => {
                g.tick(12); g.set_hl(0x4D09);
                g.tick(12); g.a = g.read8(0xD62F);
                g.tick(16); g.push16(0x4D00); g.pc = 0x3D93; return;
            }
            0x4D00 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D01 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.pc = 0x4D05;
                if g.should_yield() { return; }
            }
            0x4D05 => {
                g.tick(12); g.write8(0xD62F, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D21 => {
                g.tick(12); g.a = g.read8(0xD768);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x4D29); g.pc = 0x4D2A; return;
                }
                g.tick(12);
                g.pc = 0x4D29;
                if g.should_yield() { return; }
                continue;
            }
            0x4D29 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D2A => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_cp(0x0C);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4D30;
                if g.should_yield() { return; }
                continue;
            }
            0x4D30 => {
                g.tick(12); g.set_hl(0xD768);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFB; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x0A);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4D47;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D3C;
                if g.should_yield() { return; }
                continue;
            }
            0x4D3C => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x0B);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4D42;
                if g.should_yield() { return; }
                continue;
            }
            0x4D42 => {
                g.tick(12); g.set_hl(0xD768);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.pc = 0x4D47;
                if g.should_yield() { return; }
            }
            0x4D47 => {
                g.tick(16); g.push16(0x4D4A); g.pc = 0x2233; return;
            }
            0x4D4A => {
                g.tick(8); g.c = 0x20;
                g.tick(8); g.a = 0x9C;
                g.tick(16); g.push16(0x4D51); g.pc = 0x2211; return;
            }
            0x4D51 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0xFC;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x41;
                g.tick(16); g.push16(0x4D5E); g.pc = 0x4EAF; return;
            }
            0x4D5E => {
                g.tick(8); g.a = 0x42;
                g.tick(16); g.push16(0x4D63); g.pc = 0x4EAF; return;
            }
            0x4D63 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4D6F); g.pc = 0x2817; return;
            }
            0x4D6F => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x4D79); g.pc = 0x4D05; return;
            }
            0x4D79 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D7F => {
                g.tick(12); g.set_de(0x4D7B);
                g.tick(12); g.a = g.read8(0xD768);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4D8C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D89;
                if g.should_yield() { return; }
                continue;
            }
            0x4D89 => {
                g.tick(12); g.set_de(0x4D7A);
                g.pc = 0x4D8C;
                if g.should_yield() { return; }
            }
            0x4D8C => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4D93); g.pc = 0x363D; return;
            }
            0x4D93 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(16); g.push16(0x4D9D); g.pc = 0x4D05; return;
            }
            0x4D9D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D9E => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4DA9;
                if g.should_yield() { return; }
                continue;
            }
            0x4DA9 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xC119, g.a);
                g.tick(12); g.a = g.read8(0xD768);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DBA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DB5;
                if g.should_yield() { return; }
                continue;
            }
            0x4DB5 => {
                g.tick(8); g.a = 0x0C;
                g.tick(12); g.write8(0xC119, g.a);
                g.pc = 0x4DBA;
                if g.should_yield() { return; }
            }
            0x4DBA => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xC111, g.a);
                g.pc = 0x4DBF;
                if g.should_yield() { return; }
            }
            0x4DBF => {
                g.tick(12); g.set_de(0x4D7A);
                g.tick(12); g.a = g.read8(0xD768);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DCC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DC9;
                if g.should_yield() { return; }
                continue;
            }
            0x4DC9 => {
                g.tick(12); g.set_de(0x4D7B);
                g.pc = 0x4DCC;
                if g.should_yield() { return; }
            }
            0x4DCC => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4DD3); g.pc = 0x363D; return;
            }
            0x4DD3 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(16); g.push16(0x4DDD); g.pc = 0x4D05; return;
            }
            0x4DDD => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4DDE => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4DE9;
                if g.should_yield() { return; }
                continue;
            }
            0x4DE9 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xC121, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xC129, g.a);
                g.tick(12); g.a = g.read8(0xD768);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DFF;
                    return;
                }
                g.tick(8);
                g.pc = 0x4DFA;
                if g.should_yield() { return; }
                continue;
            }
            0x4DFA => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xC129, g.a);
                g.pc = 0x4DFF;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_18_4dff(g: &mut Gb) {
    loop {
        match g.pc {
            0x4DFF => {
                g.tick(16); g.push16(0x4E02); g.pc = 0x3DDB; return;
            }
            0x4E02 => {
                g.tick(8); g.a = 0xFC;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4E0E); g.pc = 0x2817; return;
            }
            0x4E0E => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x4F2C);
                g.tick(12); g.set_de(0x4F2C);
                g.tick(16); g.push16(0x4E1E); g.pc = 0x32F0; return;
            }
            0x4E1E => {
                g.tick(8); g.a = 0xE6;
                g.tick(12); g.write8(0xD058, g.a);
                g.tick(8); g.a = 0x2C;
                g.tick(12); g.write8(0xD05C, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(16); g.push16(0x4E33); g.pc = 0x4D05; return;
            }
            0x4E33 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E34 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4D01;
                    return;
                }
                g.tick(12);
                g.pc = 0x4E41;
                if g.should_yield() { return; }
                continue;
            }
            0x4E41 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xC111, g.a);
                g.tick(12); g.write8(0xC121, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC119, g.a);
                g.tick(12); g.write8(0xC129, g.a);
                g.tick(8); g.a = 0xFC;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(8); g.a = 0x06;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4E61); g.pc = 0x2817; return;
            }
            0x4E61 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(16); g.push16(0x4E68); g.pc = 0x2233; return;
            }
            0x4E68 => {
                g.tick(8); g.c = 0x20;
                g.tick(8); g.a = 0x9C;
                g.tick(16); g.push16(0x4E6F); g.pc = 0x2211; return;
            }
            0x4E6F => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x09;
                g.tick(16); g.push16(0x4E79); g.pc = 0x4D05; return;
            }
            0x4E79 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E7A => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(16); g.push16(0x4E82); g.pc = 0x1EB6; return;
            }
            0x4E82 => {
                g.tick(8); g.a = 0x41;
                g.tick(16); g.push16(0x4E87); g.pc = 0x4EBE; return;
            }
            0x4E87 => {
                g.tick(8); g.a = 0x42;
                g.tick(16); g.push16(0x4E8C); g.pc = 0x4EBE; return;
            }
            0x4E8C => {
                g.tick(16); g.push16(0x4E8F); g.pc = 0x231C; return;
            }
            0x4E8F => {
                g.tick(16); g.push16(0x4E92); g.pc = 0x3DDB; return;
            }
            0x4E92 => {
                g.tick(16); g.push16(0x4E95); g.pc = 0x1E8F; return;
            }
            0x4E95 => {
                g.tick(8); g.a = 0x0A;
                g.tick(16); g.push16(0x4E9A); g.pc = 0x4D05; return;
            }
            0x4E9A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E9B => {
                g.tick(16); g.push16(0x4E9E); g.pc = 0x216B; return;
            }
            0x4E9E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.set_hl(0xD768);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x00;
                g.tick(16); g.push16(0x4EAE); g.pc = 0x4D05; return;
            }
            0x4EAE => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4EAF => {
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x4EB7); g.pc = 0x3EB4; return;
            }
            0x4EB7 => {
                g.tick(16); g.push16(0x4EBA); g.pc = 0x231C; return;
            }
            0x4EBA => {
                g.tick(16); g.push16(0x4EBD); g.pc = 0x3DDB; return;
            }
            0x4EBD => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4EBE => {
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x4EC6); g.pc = 0x3EB4; return;
            }
            0x4EC6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4EC7 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x43;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x4ED6); g.pc = 0x3EB4; return;
            }
            0x4ED6 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xC109, g.a);
                g.tick(8); g.a = 0x95;
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD42E, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD364, g.a);
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD62F, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F06 => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x4F0B); g.pc = 0x372F; return;
            }
            0x4F0B => {
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xCD4F, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xCD50, g.a);
                g.tick(8); g.a = 0x4C;
                g.tick(16); g.push16(0x4F1F); g.pc = 0x3EB4; return;
            }
            0x4F1F => {
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x4F24); g.pc = 0x372F; return;
            }
            0x4F24 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4F36 => {
                g.tick(8); g.c = 0x40;
                g.tick(16); g.push16(0x4F3B); g.pc = 0x372F; return;
            }
            0x4F3B => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_18_4f3f(g: &mut Gb) {
    loop {
        match g.pc {
            0x4F3F => {
                g.tick(12); g.set_hl(0x4F75);
                g.tick(16); g.push16(0x4F45); g.pc = 0x3C36; return;
            }
            0x4F45 => {
                g.tick(12); g.set_hl(0xD7DF);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD768);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x44;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x4F59); g.pc = 0x3EB4; return;
            }
            0x4F59 => {
                g.tick(8); g.a = 0x18;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x4F63); g.pc = 0x3EB4; return;
            }
            0x4F63 => {
                g.tick(8); g.a = 0x19;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x4F6D); g.pc = 0x3EB4; return;
            }
            0x4F6D => {
                g.tick(8); g.a = 0x0B;
                g.tick(12); g.write8(0xD62F, g.a);
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4FF2 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCC29, g.a);
                g.tick(12); g.a = g.read8(0xCD37);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC28, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCC24, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC25, g.a);
                g.tick(12); g.a = g.read8(0xCD37);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_bc(0x0002);
                g.tick(12); g.set_hl(0x0003);
                g.tick(16); g.push16(0x501E); g.pc = 0x3A74; return;
            }
            0x501E => {
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(8); g.c = 0x0D;
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(16); g.push16(0x5028); g.pc = 0x16F0; return;
            }
            0x5028 => {
                g.tick(16); g.push16(0x502B); g.pc = 0x231C; return;
            }
            0x502B => {
                g.tick(16); g.push16(0x502E); g.pc = 0x50AE; return;
            }
            0x502E => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5036); g.pc = 0x3AAB; return;
            }
            0x5036 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5093;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x503A;
                if g.should_yield() { return; }
                continue;
            }
            0x503A => {
                g.tick(12); g.set_hl(0xCC5B);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(8); g.alu_cp(0x29);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5057;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x504B;
                if g.should_yield() { return; }
                continue;
            }
            0x504B => {
                g.tick(8); g.alu_cp(0x2A);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5053;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x504F;
                if g.should_yield() { return; }
                continue;
            }
            0x504F => {
                g.tick(8); g.b = 0xAB;
                g.tick(12);
                g.pc = 0x5059;
                if g.should_yield() { return; }
                continue;
            }
            0x5053 => {
                g.tick(8); g.b = 0x62;
                g.tick(12);
                g.pc = 0x5059;
                if g.should_yield() { return; }
                continue;
            }
            0x5057 => {
                g.tick(8); g.b = 0x5A;
                g.pc = 0x5059;
                if g.should_yield() { return; }
            }
            0x5059 => {
                g.tick(12); g.write8(0xD70E, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xD70F, g.a);
                g.tick(16); g.push16(0x5063); g.pc = 0x50D7; return;
            }
            0x5063 => {
                g.tick(12); g.set_hl(0x509A);
                g.tick(16); g.push16(0x5069); g.pc = 0x3C36; return;
            }
            0x5069 => {
                g.tick(16); g.push16(0x506C); g.pc = 0x35EF; return;
            }
            0x506C => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5093;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5072;
                if g.should_yield() { return; }
                continue;
            }
            0x5072 => {
                g.tick(12); g.set_hl(0x509F);
                g.tick(16); g.push16(0x5078); g.pc = 0x3C36; return;
            }
            0x5078 => {
                g.tick(12); g.a = g.read8(0xD70E);
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(8); g.b = 0x05;
                g.tick(12); g.set_hl(0x7DBB);
                g.tick(16); g.push16(0x5085); g.pc = 0x3E84; return;
            }
            0x5085 => {
                g.tick(12); g.set_hl(0x50A4);
                g.tick(16); g.push16(0x508B); g.pc = 0x3C36; return;
            }
            0x508B => {
                g.tick(12); g.set_hl(0xD7A2);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5093 => {
                g.tick(12); g.set_hl(0x50A9);
                g.tick(16); g.push16(0x5099); g.pc = 0x3C36; return;
            }
            0x5099 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x50AE => {
                g.tick(12); g.set_hl(0xCC5B);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFDB, g.a);
                g.pc = 0x50B4;
                if g.should_yield() { return; }
            }
            0x50B4 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x50B8;
                if g.should_yield() { return; }
                continue;
            }
            0x50B8 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x50BF); g.pc = 0x2EC4; return;
            }
            0x50BF => {
                g.tick(12); g.set_hl(0xC3CA);
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(12); g.set_bc(0x0028);
                g.tick(16); g.push16(0x50CA); g.pc = 0x3A74; return;
            }
            0x50CA => {
                g.tick(12); g.set_de(0xCD6D);
                g.tick(16); g.push16(0x50D0); g.pc = 0x1723; return;
            }
            0x50D0 => {
                g.tick(12); g.set_hl(0xFFDB);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x50B4;
                if g.should_yield() { return; }
                continue;
            }
            0x50D7 => {
                g.tick(12); g.a = g.read8(0xD70F);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x50E0); g.pc = 0x2E93; return;
            }
            0x50E0 => {
                g.tick(16); g.push16(0x50E3); g.pc = 0x3813; return;
            }
            0x50E3 => {
                g.tick(12); g.a = g.read8(0xD70E);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x50EC); g.pc = 0x2EC4; return;
            }
            0x50EC => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_18_50f9(g: &mut Gb) {
    loop {
        match g.pc {
            0x50F9 => {
                g.tick(16); g.push16(0x50FC); g.pc = 0x3C29; return;
            }
            0x50FC => {
                g.tick(12); g.set_hl(0x5132);
                g.tick(12); g.set_de(0x510C);
                g.tick(12); g.a = g.read8(0xD617);
                g.tick(16); g.push16(0x5108); g.pc = 0x30FC; return;
            }
            0x5108 => {
                g.tick(12); g.write8(0xD617, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5175 => {
                g.tick(12); g.set_hl(0x5132);
                g.tick(12);
                g.pc = 0x5190;
                if g.should_yield() { return; }
                continue;
            }
            0x517B => {
                g.tick(12); g.set_hl(0x513E);
                g.tick(12);
                g.pc = 0x5190;
                if g.should_yield() { return; }
                continue;
            }
            0x5181 => {
                g.tick(12); g.set_hl(0x514A);
                g.tick(12);
                g.pc = 0x5190;
                if g.should_yield() { return; }
                continue;
            }
            0x5187 => {
                g.tick(12); g.set_hl(0x5156);
                g.tick(12);
                g.pc = 0x5190;
                if g.should_yield() { return; }
                continue;
            }
            0x518D => {
                g.tick(12); g.set_hl(0x5162);
                g.pc = 0x5190;
                if g.should_yield() { return; }
            }
            0x5190 => {
                g.tick(16); g.push16(0x5193); g.pc = 0x3168; return;
            }
            0x5193 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x52B0 => {
                g.tick(16); g.push16(0x52B3); g.pc = 0x3C29; return;
            }
            0x52B3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x53EA => {
                g.tick(16); g.push16(0x53ED); g.pc = 0x3C29; return;
            }
            0x53ED => {
                g.tick(12); g.set_hl(0x53FE);
                g.tick(12); g.a = g.read8(0xD664);
                g.tick(16);
                g.pc = 0x3D93;
                return;
            }
            0x53F6 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xD664, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5408 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5409 => {
                g.tick(12); g.set_hl(0x5457);
                g.tick(16); g.push16(0x540F); g.pc = 0x34BC; return;
            }
            0x540F => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5410;
                if g.should_yield() { return; }
                continue;
            }
            0x5410 => {
                g.tick(16); g.push16(0x5413); g.pc = 0x2233; return;
            }
            0x5413 => {
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0xDE;
                g.tick(16); g.push16(0x541A); g.pc = 0x2211; return;
            }
            0x541A => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(8); g.a = 0x73;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x5429); g.pc = 0x3EB4; return;
            }
            0x5429 => {
                g.tick(16); g.push16(0x542C); g.pc = 0x3DDB; return;
            }
            0x542C => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x5433); g.pc = 0x353E; return;
            }
            0x5433 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0xF0;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5446;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5441;
                if g.should_yield() { return; }
                continue;
            }
            0x5441 => {
                g.tick(12); g.set_de(0x5452);
                g.tick(12);
                g.pc = 0x5449;
                if g.should_yield() { return; }
                continue;
            }
            0x5446 => {
                g.tick(12); g.set_de(0x5453);
                g.pc = 0x5449;
                if g.should_yield() { return; }
            }
            0x5449 => {
                g.tick(16); g.push16(0x544C); g.pc = 0x363D; return;
            }
            0x544C => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD664, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x545C => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x25);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x546C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5463;
                if g.should_yield() { return; }
                continue;
            }
            0x5463 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x0C;
                g.tick(12);
                g.pc = 0x546D;
                if g.should_yield() { return; }
                continue;
            }
            0x546C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x546D;
                if g.should_yield() { return; }
            }
            0x546D => {
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16);
                g.pc = 0x3488;
                return;
            }
            0x5476 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x547C;
                if g.should_yield() { return; }
                continue;
            }
            0x547C => {
                g.tick(16); g.push16(0x547F); g.pc = 0x545C; return;
            }
            0x547F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x548A); g.pc = 0x2817; return;
            }
            0x548A => {
                g.tick(16); g.push16(0x548D); g.pc = 0x3DDB; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_18_548d(g: &mut Gb) {
    loop {
        match g.pc {
            0x548D => {
                g.tick(8); g.a = 0xF2;
                g.tick(12); g.write8(0xD058, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD05C, g.a);
                g.tick(16); g.push16(0x549A); g.pc = 0x545C; return;
            }
            0x549A => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD664, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x54A0 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x53F6;
                    return;
                }
                g.tick(12);
                g.pc = 0x54A8;
                if g.should_yield() { return; }
                continue;
            }
            0x54A8 => {
                g.tick(16); g.push16(0x54AB); g.pc = 0x545C; return;
            }
            0x54AB => {
                g.tick(8); g.a = 0xF0;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x54B7); g.pc = 0x2817; return;
            }
            0x54B7 => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x54BE); g.pc = 0x353E; return;
            }
            0x54BE => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x25);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54CA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54C5;
                if g.should_yield() { return; }
                continue;
            }
            0x54C5 => {
                g.tick(12); g.set_de(0x54E7);
                g.tick(12);
                g.pc = 0x54CD;
                if g.should_yield() { return; }
                continue;
            }
            0x54CA => {
                g.tick(12); g.set_de(0x54E5);
                g.pc = 0x54CD;
                if g.should_yield() { return; }
            }
            0x54CD => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x54D4); g.pc = 0x363D; return;
            }
            0x54D4 => {
                g.tick(16); g.push16(0x54D7); g.pc = 0x2233; return;
            }
            0x54D7 => {
                g.tick(8); g.b = 0x02;
                g.tick(12); g.set_hl(0x59BD);
                g.tick(16); g.push16(0x54DF); g.pc = 0x3E84; return;
            }
            0x54DF => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD664, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x54EC => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x54F2;
                if g.should_yield() { return; }
                continue;
            }
            0x54F2 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x73;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x5500); g.pc = 0x3EB4; return;
            }
            0x5500 => {
                g.tick(16); g.push16(0x5503); g.pc = 0x216B; return;
            }
            0x5503 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD664, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5515 => {
                g.tick(12); g.set_hl(0x552E);
                g.tick(16); g.push16(0x551B); g.pc = 0x3C36; return;
            }
            0x551B => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5533);
                g.tick(12); g.set_de(0x5538);
                g.tick(16); g.push16(0x552B); g.pc = 0x32F0; return;
            }
            0x552B => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5641 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); g.op_rrca();
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_t = g.h; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.pc = 0x565C;
                if g.should_yield() { return; }
            }
            0x565C => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x56DC => {
                g.tick(16); g.push16(0x56DF); g.pc = 0x3C29; return;
            }
            0x56DF => {
                g.tick(12); g.set_hl(0x56FF);
                g.tick(12); g.set_de(0x56EF);
                g.tick(12); g.a = g.read8(0xD616);
                g.tick(16); g.push16(0x56EB); g.pc = 0x30FC; return;
            }
            0x56EB => {
                g.tick(12); g.write8(0xD616, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5728 => {
                g.tick(12); g.set_hl(0x56FF);
                g.tick(16); g.push16(0x572E); g.pc = 0x3168; return;
            }
            0x572E => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5741 => {
                g.tick(12); g.set_hl(0x570B);
                g.tick(16); g.push16(0x5747); g.pc = 0x3168; return;
            }
            0x5747 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x57E1 => {
                g.tick(16); g.push16(0x57E4); g.pc = 0x3C29; return;
            }
            0x57E4 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5812 => {
                g.tick(12); g.set_hl(0x5835);
                g.tick(16); g.push16(0x5818); g.pc = 0x3C36; return;
            }
            0x5818 => {
                g.tick(8); g.a = g.read8(0xFFD3);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5823;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x581E;
                if g.should_yield() { return; }
                continue;
            }
            0x581E => {
                g.tick(12); g.set_hl(0x583A);
                g.tick(12);
                g.pc = 0x582F;
                return;
            }
            0x5823 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x582C;
                    return;
                }
                g.tick(8);
                g.pc = 0x5827;
                if g.should_yield() { return; }
                continue;
            }
            0x5827 => {
                g.tick(12); g.set_hl(0x583F);
                g.tick(12);
                g.pc = 0x582F;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_18_582c(g: &mut Gb) {
    loop {
        match g.pc {
            0x582C => {
                g.tick(12); g.set_hl(0x5844);
                g.pc = 0x582F;
                if g.should_yield() { return; }
            }
            0x582F => {
                g.tick(16); g.push16(0x5832); g.pc = 0x3C36; return;
            }
            0x5832 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x58C3 => {
                g.tick(16); g.push16(0x58C6); g.pc = 0x58C9; return;
            }
            0x58C6 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x58C9 => {
                g.tick(12); g.a = g.read8(0xD802);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x58CF;
                if g.should_yield() { return; }
                continue;
            }
            0x58CF => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58DC => {
                g.tick(12); g.a = g.read8(0xD802);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5911;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58E3;
                if g.should_yield() { return; }
                continue;
            }
            0x58E3 => {
                g.tick(12); g.set_hl(0x591A);
                g.tick(16); g.push16(0x58E9); g.pc = 0x3C36; return;
            }
            0x58E9 => {
                g.tick(12); g.set_hl(0x5950);
                g.tick(16); g.push16(0x58EF); g.pc = 0x3C36; return;
            }
            0x58EF => {
                g.tick(12); g.set_bc(0xC401);
                g.tick(16); g.push16(0x58F5); g.pc = 0x3E3F; return;
            }
            0x58F5 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5909;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58F7;
                if g.should_yield() { return; }
                continue;
            }
            0x58F7 => {
                g.tick(12); g.set_hl(0x5955);
                g.tick(16); g.push16(0x58FD); g.pc = 0x3C36; return;
            }
            0x58FD => {
                g.tick(12); g.set_hl(0xD802);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x5917;
                if g.should_yield() { return; }
                continue;
            }
            0x5909 => {
                g.tick(12); g.set_hl(0x5960);
                g.tick(16); g.push16(0x590F); g.pc = 0x3C36; return;
            }
            0x590F => {
                g.tick(12);
                g.pc = 0x5917;
                if g.should_yield() { return; }
                continue;
            }
            0x5911 => {
                g.tick(12); g.set_hl(0x595B);
                g.tick(16); g.push16(0x5917); g.pc = 0x3C36; return;
            }
            0x5917 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x591F => {
                g.tick(12); g.a = g.read8(0xC0EF);
                g.tick(8); g.alu_cp(0x1F);
                g.tick(12); g.write8(0xC0F0, g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5931;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5929;
                if g.should_yield() { return; }
                continue;
            }
            0x5929 => {
                g.tick(16); g.push16(0x592C); g.pc = 0x2233; return;
            }
            0x592C => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xC0EF, g.a);
                g.pc = 0x5931;
                if g.should_yield() { return; }
            }
            0x5931 => {
                g.tick(8); g.a = 0xE8;
                g.tick(12); g.write8(0xC0EE, g.a);
                g.tick(16); g.push16(0x5939); g.pc = 0x2238; return;
            }
            0x5939 => {
                g.tick(12); g.a = g.read8(0xC026);
                g.tick(8); g.alu_cp(0xE8);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5939;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5940;
                if g.should_yield() { return; }
                continue;
            }
            0x5940 => {
                g.tick(16); g.push16(0x5943); g.pc = 0x216B; return;
            }
            0x5943 => {
                g.tick(12); g.set_hl(0xD802);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x599F => {
                g.tick(16); g.push16(0x59A2); g.pc = 0x3C29; return;
            }
            0x59A2 => {
                g.tick(12); g.set_hl(0x59CE);
                g.tick(12); g.set_de(0x59B2);
                g.tick(12); g.a = g.read8(0xD607);
                g.tick(16); g.push16(0x59AE); g.pc = 0x30FC; return;
            }
            0x59AE => {
                g.tick(12); g.write8(0xD607, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A00 => {
                g.tick(12); g.set_hl(0x59CE);
                g.tick(16); g.push16(0x5A06); g.pc = 0x3168; return;
            }
            0x5A06 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5A0A => {
                g.tick(12); g.set_hl(0x59DA);
                g.tick(16); g.push16(0x5A10); g.pc = 0x3168; return;
            }
            0x5A10 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5A14 => {
                g.tick(12); g.set_hl(0x59E6);
                g.tick(16); g.push16(0x5A1A); g.pc = 0x3168; return;
            }
            0x5A1A => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5A1E => {
                g.tick(12); g.set_hl(0x59F2);
                g.tick(16); g.push16(0x5A24); g.pc = 0x3168; return;
            }
            0x5A24 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

