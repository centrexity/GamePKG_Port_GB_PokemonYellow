// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x14 (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_14_493b(g: &mut Gb) {
    loop {
        match g.pc {
            0x493B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C00 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x4CA9 => {
                g.tick(12); g.set_hl(0xD7E6);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(0, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x4CB3); g.pc = 0x4CC6; return;
                }
                g.tick(12);
                g.pc = 0x4CB3;
                if g.should_yield() { return; }
                continue;
            }
            0x4CB3 => {
                g.tick(16); g.push16(0x4CB6); g.pc = 0x3C29; return;
            }
            0x4CB6 => {
                g.tick(12); g.set_hl(0x4D3A);
                g.tick(12); g.set_de(0x4D1C);
                g.tick(12); g.a = g.read8(0xD627);
                g.tick(16); g.push16(0x4CC2); g.pc = 0x30FC; return;
            }
            0x4CC2 => {
                g.tick(12); g.write8(0xD627, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4CC6 => {
                g.tick(12); g.a = g.read8(0xD87F);
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CEF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CCF;
                if g.should_yield() { return; }
                continue;
            }
            0x4CCF => {
                g.tick(8); g.a = 0xDF;
                g.tick(16); g.push16(0x4CD4); g.pc = 0x4D0C; return;
            }
            0x4CD4 => {
                g.tick(8); g.a = 0xE0;
                g.tick(16); g.push16(0x4CD9); g.pc = 0x4D0C; return;
            }
            0x4CD9 => {
                g.tick(12); g.set_hl(0x4CE8);
                g.pc = 0x4CDC;
                if g.should_yield() { return; }
            }
            0x4CDC => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CEF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CE1;
                if g.should_yield() { return; }
                continue;
            }
            0x4CE1 => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x4CE5); g.pc = 0x4D14; return;
            }
            0x4CE5 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x4CDC;
                if g.should_yield() { return; }
                continue;
            }
            0x4CEF => {
                g.tick(12); g.a = g.read8(0xD880);
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4CF7;
                if g.should_yield() { return; }
                continue;
            }
            0x4CF7 => {
                g.tick(8); g.a = 0xE5;
                g.tick(16); g.push16(0x4CFC); g.pc = 0x4D0C; return;
            }
            0x4CFC => {
                g.tick(8); g.a = 0xE6;
                g.tick(16); g.push16(0x4D01); g.pc = 0x4D0C; return;
            }
            0x4D01 => {
                g.tick(8); g.a = 0xE9;
                g.tick(16); g.push16(0x4D06); g.pc = 0x4D14; return;
            }
            0x4D06 => {
                g.tick(8); g.a = 0xEA;
                g.tick(16); g.push16(0x4D0B); g.pc = 0x4D14; return;
            }
            0x4D0B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D0C => {
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x4D14 => {
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x4DB4 => {
                g.tick(12); g.set_hl(0x4D3A);
                g.tick(16); g.push16(0x4DBA); g.pc = 0x3168; return;
            }
            0x4DBA => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4DBE => {
                g.tick(12); g.set_hl(0x4D46);
                g.tick(16); g.push16(0x4DC4); g.pc = 0x3168; return;
            }
            0x4DC4 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4DC8 => {
                g.tick(12); g.set_hl(0x4D52);
                g.tick(16); g.push16(0x4DCE); g.pc = 0x3168; return;
            }
            0x4DCE => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4DD2 => {
                g.tick(12); g.set_hl(0x4D5E);
                g.tick(16); g.push16(0x4DD8); g.pc = 0x3168; return;
            }
            0x4DD8 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4DDC => {
                g.tick(12); g.set_hl(0x4D6A);
                g.tick(16); g.push16(0x4DE2); g.pc = 0x3168; return;
            }
            0x4DE2 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4DE6 => {
                g.tick(12); g.set_hl(0x4D76);
                g.tick(16); g.push16(0x4DEC); g.pc = 0x3168; return;
            }
            0x4DEC => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4DF0 => {
                g.tick(12); g.set_hl(0x4D82);
                g.tick(16); g.push16(0x4DF6); g.pc = 0x3168; return;
            }
            0x4DF6 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4DFA => {
                g.tick(12); g.set_hl(0x4D8E);
                g.tick(16); g.push16(0x4E00); g.pc = 0x3168; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_14_4e00(g: &mut Gb) {
    loop {
        match g.pc {
            0x4E00 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4E04 => {
                g.tick(12); g.set_hl(0x4D9A);
                g.tick(16); g.push16(0x4E0A); g.pc = 0x3168; return;
            }
            0x4E0A => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4E0E => {
                g.tick(12); g.set_hl(0x4DA6);
                g.tick(16); g.push16(0x4E14); g.pc = 0x3168; return;
            }
            0x4E14 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4EB2 => {
                g.tick(16); g.push16(0x4EB5); g.pc = 0x3C29; return;
            }
            0x4EB5 => {
                g.tick(12); g.set_hl(0x4EBE);
                g.tick(12); g.a = g.read8(0xD609);
                g.tick(16);
                g.pc = 0x3D93;
                return;
            }
            0x4ECE => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xD609, g.a);
                g.pc = 0x4ED5;
                if g.should_yield() { return; }
            }
            0x4ED5 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4ED6 => {
                g.tick(8); g.a = 0xE1;
                g.tick(12); g.write8(0xD058, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD05C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4EE1 => {
                g.tick(8); g.a = 0xF2;
                g.tick(12); g.write8(0xD058, g.a);
                g.tick(12); g.a = g.read8(0xD714);
                g.tick(8); g.alu_add(0x07);
                g.tick(12); g.write8(0xD05C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4EEF => {
                g.tick(12); g.set_de(0x4F04);
                g.tick(12); g.a = g.read8(0xCF0D);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EFA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EF9;
                if g.should_yield() { return; }
                continue;
            }
            0x4EF9 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.pc = 0x4EFA;
                if g.should_yield() { return; }
            }
            0x4EFA => {
                g.tick(16); g.push16(0x4EFD); g.pc = 0x363D; return;
            }
            0x4EFD => {
                g.tick(8); g.a = 0x0C;
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16);
                g.pc = 0x3488;
                return;
            }
            0x4F09 => {
                g.tick(12); g.a = g.read8(0xD7EA);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4F0F;
                if g.should_yield() { return; }
                continue;
            }
            0x4F0F => {
                g.tick(12); g.set_hl(0x4F36);
                g.tick(16); g.push16(0x4F15); g.pc = 0x34BC; return;
            }
            0x4F15 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4F16;
                if g.should_yield() { return; }
                continue;
            }
            0x4F16 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(12); g.write8(0xCF0D, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0xF0;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(12); g.a = g.read8(0xD7EA);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F3B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F30;
                if g.should_yield() { return; }
                continue;
            }
            0x4F30 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5055;
                    return;
                }
                g.tick(12);
                g.pc = 0x4F35;
                if g.should_yield() { return; }
                continue;
            }
            0x4F35 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F3B => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD4F, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD50, g.a);
                g.tick(8); g.a = 0x4C;
                g.tick(16); g.push16(0x4F49); g.pc = 0x3EB4; return;
            }
            0x4F49 => {
                g.tick(12); g.a = g.read8(0xD6FF);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F52;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F4F;
                if g.should_yield() { return; }
                continue;
            }
            0x4F4F => {
                g.tick(16); g.push16(0x4F52); g.pc = 0x2233; return;
            }
            0x4F52 => {
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0xDE;
                g.tick(16); g.push16(0x4F59); g.pc = 0x2211; return;
            }
            0x4F59 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4F60); g.pc = 0x4EEF; return;
            }
            0x4F60 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD609, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F66 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4F6C;
                if g.should_yield() { return; }
                continue;
            }
            0x4F6C => {
                g.tick(12); g.a = g.read8(0xCF0D);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F7C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F73;
                if g.should_yield() { return; }
                continue;
            }
            0x4F73 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(12);
                g.pc = 0x4F7E;
                if g.should_yield() { return; }
                continue;
            }
            0x4F7C => {
                g.tick(8); g.a = 0x0C;
                g.pc = 0x4F7E;
                if g.should_yield() { return; }
            }
            0x4F7E => {
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4F87); g.pc = 0x3488; return;
            }
            0x4F87 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4F92); g.pc = 0x2817; return;
            }
            0x4F92 => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x4FAB);
                g.tick(12); g.set_de(0x4FB0);
                g.tick(16); g.push16(0x4FA2); g.pc = 0x32F0; return;
            }
            0x4FA2 => {
                g.tick(16); g.push16(0x4FA5); g.pc = 0x4ED6; return;
            }
            0x4FA5 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD609, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_14_4fb5(g: &mut Gb) {
    loop {
        match g.pc {
            0x4FB5 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4ECE;
                    return;
                }
                g.tick(12);
                g.pc = 0x4FBD;
                if g.should_yield() { return; }
                continue;
            }
            0x4FBD => {
                g.tick(12); g.a = g.read8(0xD714);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FC9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FC4;
                if g.should_yield() { return; }
                continue;
            }
            0x4FC4 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD714, g.a);
                g.pc = 0x4FC9;
                if g.should_yield() { return; }
            }
            0x4FC9 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FD3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FCF;
                if g.should_yield() { return; }
                continue;
            }
            0x4FCF => {
                g.tick(8); g.a = 0x04;
                g.tick(12);
                g.pc = 0x4FD5;
                if g.should_yield() { return; }
                continue;
            }
            0x4FD3 => {
                g.tick(8); g.a = 0x0C;
                g.pc = 0x4FD5;
                if g.should_yield() { return; }
            }
            0x4FD5 => {
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4FDE); g.pc = 0x3488; return;
            }
            0x4FDE => {
                g.tick(8); g.a = 0xF0;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.set_hl(0xD7EA);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4FEF); g.pc = 0x2817; return;
            }
            0x4FEF => {
                g.tick(16); g.push16(0x4FF2); g.pc = 0x2233; return;
            }
            0x4FF2 => {
                g.tick(8); g.b = 0x02;
                g.tick(12); g.set_hl(0x59BD);
                g.tick(16); g.push16(0x4FFA); g.pc = 0x3E84; return;
            }
            0x4FFA => {
                g.tick(12); g.a = g.read8(0xCF0D);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5006;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5001;
                if g.should_yield() { return; }
                continue;
            }
            0x5001 => {
                g.tick(16); g.push16(0x5004); g.pc = 0x500F; return;
            }
            0x5004 => {
                g.tick(12);
                g.pc = 0x5009;
                if g.should_yield() { return; }
                continue;
            }
            0x5006 => {
                g.tick(16); g.push16(0x5009); g.pc = 0x5014; return;
            }
            0x5009 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD609, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x500F => {
                g.tick(12); g.set_de(0x501E);
                g.tick(12);
                g.pc = 0x5017;
                if g.should_yield() { return; }
                continue;
            }
            0x5014 => {
                g.tick(12); g.set_de(0x5026);
                g.pc = 0x5017;
                if g.should_yield() { return; }
            }
            0x5017 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16);
                g.pc = 0x363D;
                return;
            }
            0x5031 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5037;
                if g.should_yield() { return; }
                continue;
            }
            0x5037 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x23;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x5045); g.pc = 0x3EB4; return;
            }
            0x5045 => {
                g.tick(16); g.push16(0x5048); g.pc = 0x216B; return;
            }
            0x5048 => {
                g.tick(12); g.set_hl(0xD7EA);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD609, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5055 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCD4F, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD50, g.a);
                g.tick(8); g.a = 0x4C;
                g.tick(16); g.push16(0x5063); g.pc = 0x3EB4; return;
            }
            0x5063 => {
                g.tick(12); g.a = g.read8(0xD6FF);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x506C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5069;
                if g.should_yield() { return; }
                continue;
            }
            0x5069 => {
                g.tick(16); g.push16(0x506C); g.pc = 0x2233; return;
            }
            0x506C => {
                g.tick(16); g.push16(0x506F); g.pc = 0x2233; return;
            }
            0x506F => {
                g.tick(8); g.b = 0x02;
                g.tick(12); g.set_hl(0x59DB);
                g.tick(16); g.push16(0x5077); g.pc = 0x3E84; return;
            }
            0x5077 => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x507E); g.pc = 0x4EEF; return;
            }
            0x507E => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD609, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5084 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x508A;
                if g.should_yield() { return; }
                continue;
            }
            0x508A => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(12); g.a = g.read8(0xCF0D);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x509E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5095;
                if g.should_yield() { return; }
                continue;
            }
            0x5095 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(12);
                g.pc = 0x50A5;
                if g.should_yield() { return; }
                continue;
            }
            0x509E => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x0C;
                g.pc = 0x50A5;
                if g.should_yield() { return; }
            }
            0x50A5 => {
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x50AA); g.pc = 0x3488; return;
            }
            0x50AA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x50B5); g.pc = 0x2817; return;
            }
            0x50B5 => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x50CE);
                g.tick(12); g.set_de(0x50D3);
                g.tick(16); g.push16(0x50C5); g.pc = 0x32F0; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_14_50c5(g: &mut Gb) {
    loop {
        match g.pc {
            0x50C5 => {
                g.tick(16); g.push16(0x50C8); g.pc = 0x4EE1; return;
            }
            0x50C8 => {
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD609, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x50D8 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4ECE;
                    return;
                }
                g.tick(12);
                g.pc = 0x50E0;
                if g.should_yield() { return; }
                continue;
            }
            0x50E0 => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(12); g.a = g.read8(0xCF0D);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50F4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50EB;
                if g.should_yield() { return; }
                continue;
            }
            0x50EB => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(12);
                g.pc = 0x50FB;
                if g.should_yield() { return; }
                continue;
            }
            0x50F4 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x0C;
                g.pc = 0x50FB;
                if g.should_yield() { return; }
            }
            0x50FB => {
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x5100); g.pc = 0x3488; return;
            }
            0x5100 => {
                g.tick(8); g.a = 0xF0;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.set_hl(0xD7EA);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x5111); g.pc = 0x2817; return;
            }
            0x5111 => {
                g.tick(16); g.push16(0x5114); g.pc = 0x2233; return;
            }
            0x5114 => {
                g.tick(8); g.b = 0x02;
                g.tick(12); g.set_hl(0x59E7);
                g.tick(16); g.push16(0x511C); g.pc = 0x3E84; return;
            }
            0x511C => {
                g.tick(12); g.a = g.read8(0xCF0D);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5128;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5123;
                if g.should_yield() { return; }
                continue;
            }
            0x5123 => {
                g.tick(16); g.push16(0x5126); g.pc = 0x5131; return;
            }
            0x5126 => {
                g.tick(12);
                g.pc = 0x512B;
                if g.should_yield() { return; }
                continue;
            }
            0x5128 => {
                g.tick(16); g.push16(0x512B); g.pc = 0x5136; return;
            }
            0x512B => {
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xD609, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5131 => {
                g.tick(12); g.set_de(0x5140);
                g.tick(12);
                g.pc = 0x5139;
                if g.should_yield() { return; }
                continue;
            }
            0x5136 => {
                g.tick(12); g.set_de(0x5141);
                g.pc = 0x5139;
                if g.should_yield() { return; }
            }
            0x5139 => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16);
                g.pc = 0x363D;
                return;
            }
            0x5145 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x514B;
                if g.should_yield() { return; }
                continue;
            }
            0x514B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x24;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x5159); g.pc = 0x3EB4; return;
            }
            0x5159 => {
                g.tick(16); g.push16(0x515C); g.pc = 0x216B; return;
            }
            0x515C => {
                g.tick(12); g.set_hl(0xD7EA);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x07;
                g.tick(12); g.write8(0xD609, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5170 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5B27);
                g.tick(16); g.push16(0x5178); g.pc = 0x3E84; return;
            }
            0x5178 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x517C => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5B47);
                g.tick(16); g.push16(0x5184); g.pc = 0x3E84; return;
            }
            0x5184 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5188 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5B67);
                g.tick(16); g.push16(0x5190); g.pc = 0x3E84; return;
            }
            0x5190 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5193 => {
                g.tick(16); g.push16(0x5196); g.pc = 0x51A2; return;
            }
            0x5196 => {
                g.tick(16); g.push16(0x5199); g.pc = 0x3C29; return;
            }
            0x5199 => {
                g.tick(12); g.set_hl(0x51CC);
                g.tick(12); g.a = g.read8(0xD666);
                g.tick(16);
                g.pc = 0x3D93;
                return;
            }
            0x51A2 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x51AA;
                if g.should_yield() { return; }
                continue;
            }
            0x51AA => {
                g.tick(12); g.set_hl(0xD7ED);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD812);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x7C;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x51C2); g.pc = 0x3EB4; return;
            }
            0x51C2 => {
                g.tick(8); g.a = 0x60;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x51D2 => {
                g.tick(12); g.set_hl(0x520E);
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.e = 0x00;
                g.tick(8); g.c = 0x07;
                g.pc = 0x51DD;
                if g.should_yield() { return; }
            }
            0x51DD => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x51E1;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_14_51e1(g: &mut Gb) {
    loop {
        match g.pc {
            0x51E1 => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51DD;
                    return;
                }
                g.tick(8);
                g.pc = 0x51E6;
                if g.should_yield() { return; }
                continue;
            }
            0x51E6 => {
                g.tick(8); g.alu_cp(0x23);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51F0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51EA;
                if g.should_yield() { return; }
                continue;
            }
            0x51EA => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x0E);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x51F0;
                if g.should_yield() { return; }
                continue;
            }
            0x51F0 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(8); g.b = 0x02;
                g.tick(12); g.set_hl(0xD7EC);
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x5201); g.pc = 0x3EB4; return;
            }
            0x5201 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5204;
                if g.should_yield() { return; }
                continue;
            }
            0x5204 => {
                g.tick(16); g.push16(0x5207); g.pc = 0x5216; return;
            }
            0x5207 => {
                g.tick(16); g.push16(0x520A); g.pc = 0x2817; return;
            }
            0x520A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5216 => {
                g.tick(12); g.set_hl(0x522F);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.set_de(0xCD6D);
                g.pc = 0x5227;
                if g.should_yield() { return; }
            }
            0x5227 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.alu_cp(0x50);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5227;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x522E;
                if g.should_yield() { return; }
                continue;
            }
            0x522E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5291 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(8); g.a = 0x80;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC109, g.a);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(16);
                g.pc = 0x3415;
                return;
            }
            0x52A5 => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x52AA;
                if g.should_yield() { return; }
                continue;
            }
            0x52AA => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD666, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x52C1 => {
                g.tick(8); g.a = 0x06;
                g.tick(16); g.push16(0x52C6); g.pc = 0x52FF; return;
            }
            0x52C6 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x52CA => {
                g.tick(8); g.a = 0x05;
                g.tick(16); g.push16(0x52CF); g.pc = 0x52FF; return;
            }
            0x52CF => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x52D3 => {
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x52D8); g.pc = 0x52FF; return;
            }
            0x52D8 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x52DC => {
                g.tick(8); g.a = 0x03;
                g.tick(16); g.push16(0x52E1); g.pc = 0x52FF; return;
            }
            0x52E1 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x52E5 => {
                g.tick(8); g.a = 0x02;
                g.tick(16); g.push16(0x52EA); g.pc = 0x52FF; return;
            }
            0x52EA => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x52EE => {
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x52F3); g.pc = 0x52FF; return;
            }
            0x52F3 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x52F7 => {
                g.tick(8); g.a = 0x00;
                g.tick(16); g.push16(0x52FC); g.pc = 0x52FF; return;
            }
            0x52FC => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x52FF => {
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(16); g.push16(0x5305); g.pc = 0x5216; return;
            }
            0x5305 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x02;
                g.tick(12); g.set_hl(0xD355);
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x5314); g.pc = 0x3EB4; return;
            }
            0x5314 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5327;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5318;
                if g.should_yield() { return; }
                continue;
            }
            0x5318 => {
                g.tick(12); g.set_hl(0x5347);
                g.tick(16); g.push16(0x531E); g.pc = 0x3C36; return;
            }
            0x531E => {
                g.tick(16); g.push16(0x5321); g.pc = 0x5291; return;
            }
            0x5321 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD666, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5327 => {
                g.tick(12); g.set_hl(0x5357);
                g.tick(16); g.push16(0x532D); g.pc = 0x3C36; return;
            }
            0x532D => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(12); g.set_hl(0xD7EC);
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x533B); g.pc = 0x3EB4; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_14_533b(g: &mut Gb) {
    loop {
        match g.pc {
            0x533B => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD666, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x534C => {
                g.tick(8); g.a = 0xA5;
                g.tick(16); g.push16(0x5351); g.pc = 0x3736; return;
            }
            0x5351 => {
                g.tick(16); g.push16(0x5354); g.pc = 0x373E; return;
            }
            0x5354 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5366 => {
                g.tick(16); g.push16(0x5369); g.pc = 0x3C29; return;
            }
            0x5369 => {
                g.tick(12); g.set_hl(0x5416);
                g.tick(12); g.set_de(0x5384);
                g.tick(12); g.a = g.read8(0xD601);
                g.tick(16); g.push16(0x5375); g.pc = 0x30FC; return;
            }
            0x5375 => {
                g.tick(12); g.write8(0xD601, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5460 => {
                g.tick(12); g.set_hl(0xD7EF);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD7EE);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54B4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x546C;
                if g.should_yield() { return; }
                continue;
            }
            0x546C => {
                g.tick(12); g.set_hl(0x54CB);
                g.pc = 0x546F;
                if g.should_yield() { return; }
            }
            0x546F => {
                g.tick(16); g.push16(0x5472); g.pc = 0x3C36; return;
            }
            0x5472 => {
                g.tick(12); g.set_bc(0x3101);
                g.tick(16); g.push16(0x5478); g.pc = 0x3E3F; return;
            }
            0x5478 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x54BD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x547A;
                if g.should_yield() { return; }
                continue;
            }
            0x547A => {
                g.tick(12); g.set_hl(0xD7EE);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x54D5);
                g.tick(16); g.push16(0x5485); g.pc = 0x3C36; return;
            }
            0x5485 => {
                g.tick(12); g.set_hl(0x54E1);
                g.tick(16); g.push16(0x548B); g.pc = 0x3C36; return;
            }
            0x548B => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x54E6);
                g.tick(12); g.set_de(0x54E6);
                g.tick(16); g.push16(0x549B); g.pc = 0x32F0; return;
            }
            0x549B => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x54A3); g.pc = 0x3306; return;
            }
            0x54A3 => {
                g.tick(16); g.push16(0x54A6); g.pc = 0x3273; return;
            }
            0x54A6 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD601, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x54B4 => {
                g.tick(12); g.set_hl(0x54EB);
                g.tick(16); g.push16(0x54BA); g.pc = 0x3C36; return;
            }
            0x54BA => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x54BD => {
                g.tick(12); g.set_hl(0x54DC);
                g.tick(16); g.push16(0x54C3); g.pc = 0x3C36; return;
            }
            0x54C3 => {
                g.tick(12); g.set_hl(0xD7EF);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x54F1 => {
                g.tick(12); g.set_hl(0x5416);
                g.tick(16); g.push16(0x54F7); g.pc = 0x3168; return;
            }
            0x54F7 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x54FB => {
                g.tick(12); g.set_hl(0x5422);
                g.tick(16); g.push16(0x5501); g.pc = 0x3168; return;
            }
            0x5501 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5505 => {
                g.tick(12); g.set_hl(0x542E);
                g.tick(16); g.push16(0x550B); g.pc = 0x3168; return;
            }
            0x550B => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x550F => {
                g.tick(12); g.set_hl(0x543A);
                g.tick(16); g.push16(0x5515); g.pc = 0x3168; return;
            }
            0x5515 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5519 => {
                g.tick(12); g.set_hl(0x5446);
                g.tick(16); g.push16(0x551F); g.pc = 0x3168; return;
            }
            0x551F => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5523 => {
                g.tick(12); g.set_hl(0x5452);
                g.tick(16); g.push16(0x5529); g.pc = 0x3168; return;
            }
            0x5529 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x55F3 => {
                g.tick(16); g.push16(0x55F6); g.pc = 0x3C29; return;
            }
            0x55F6 => {
                g.tick(12); g.set_hl(0x5679);
                g.tick(12); g.set_de(0x565D);
                g.tick(12); g.a = g.read8(0xD602);
                g.tick(16); g.push16(0x5602); g.pc = 0x30FC; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_14_5602(g: &mut Gb) {
    loop {
        match g.pc {
            0x5602 => {
                g.tick(12); g.write8(0xD602, g.a);
                g.tick(16); g.push16(0x5608); g.pc = 0x5609; return;
            }
            0x5608 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5609 => {
                g.tick(12); g.set_hl(0xD492);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFB; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xF7; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xEF; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD660, g.a);
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5620;
                if g.should_yield() { return; }
                continue;
            }
            0x5620 => {
                g.tick(12); g.set_hl(0xD7F1);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5626;
                if g.should_yield() { return; }
                continue;
            }
            0x5626 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5638;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x562A;
                if g.should_yield() { return; }
                continue;
            }
            0x562A => {
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x61;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x5636); g.pc = 0x3EB4; return;
            }
            0x5636 => {
                g.tick(12);
                g.pc = 0x565C;
                if g.should_yield() { return; }
                continue;
            }
            0x5638 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(4, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x565C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x563C;
                if g.should_yield() { return; }
                continue;
            }
            0x563C => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x25;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x5648); g.pc = 0x3EB4; return;
            }
            0x5648 => {
                g.tick(8); g.a = 0x62;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x5652); g.pc = 0x3EB4; return;
            }
            0x5652 => {
                g.tick(8); g.a = 0x63;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x565C); g.pc = 0x3EB4; return;
            }
            0x565C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56E7 => {
                g.tick(12); g.set_hl(0x5679);
                g.tick(16); g.push16(0x56ED); g.pc = 0x3168; return;
            }
            0x56ED => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x56F1 => {
                g.tick(12); g.set_hl(0x5685);
                g.tick(16); g.push16(0x56F7); g.pc = 0x3168; return;
            }
            0x56F7 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x56FB => {
                g.tick(12); g.set_hl(0x5691);
                g.tick(16); g.push16(0x5701); g.pc = 0x3168; return;
            }
            0x5701 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5705 => {
                g.tick(12); g.set_hl(0x569D);
                g.tick(16); g.push16(0x570B); g.pc = 0x3168; return;
            }
            0x570B => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x570F => {
                g.tick(12); g.set_hl(0x56A9);
                g.tick(16); g.push16(0x5715); g.pc = 0x3168; return;
            }
            0x5715 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5719 => {
                g.tick(12); g.set_hl(0x56B5);
                g.tick(16); g.push16(0x571F); g.pc = 0x3168; return;
            }
            0x571F => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5723 => {
                g.tick(12); g.set_hl(0x56C1);
                g.tick(16); g.push16(0x5729); g.pc = 0x3168; return;
            }
            0x5729 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x572D => {
                g.tick(12); g.set_hl(0x56CD);
                g.tick(16); g.push16(0x5733); g.pc = 0x3168; return;
            }
            0x5733 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5737 => {
                g.tick(12); g.set_hl(0x56D9);
                g.tick(16); g.push16(0x573D); g.pc = 0x3168; return;
            }
            0x573D => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x57D8 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x57E2); g.pc = 0x57FF; return;
                }
                g.tick(12);
                g.pc = 0x57E2;
                if g.should_yield() { return; }
                continue;
            }
            0x57E2 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x57EC); g.pc = 0x5804; return;
                }
                g.tick(12);
                g.pc = 0x57EC;
                if g.should_yield() { return; }
                continue;
            }
            0x57EC => {
                g.tick(16); g.push16(0x57EF); g.pc = 0x3C29; return;
            }
            0x57EF => {
                g.tick(12); g.set_hl(0x5877);
                g.tick(12); g.set_de(0x5826);
                g.tick(12); g.a = g.read8(0xD63E);
                g.tick(16); g.push16(0x57FB); g.pc = 0x30FC; return;
            }
            0x57FB => {
                g.tick(12); g.write8(0xD63E, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x57FF => {
                g.tick(12); g.set_hl(0xD868);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.pc = 0x5804;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_14_5804(g: &mut Gb) {
    loop {
        match g.pc {
            0x5804 => {
                g.tick(12); g.a = g.read8(0xD7ED);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5815;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x580B;
                if g.should_yield() { return; }
                continue;
            }
            0x580B => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x15;
                g.tick(12); g.set_bc(0x0403);
                g.tick(16); g.push16(0x5814); g.pc = 0x581D; return;
            }
            0x5814 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x5815;
                if g.should_yield() { return; }
            }
            0x5815 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5818;
                if g.should_yield() { return; }
                continue;
            }
            0x5818 => {
                g.tick(8); g.a = 0x1D;
                g.tick(12); g.set_bc(0x070B);
                g.pc = 0x581D;
                if g.should_yield() { return; }
            }
            0x581D => {
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(8); g.a = 0x17;
                g.tick(16); g.push16(0x5825); g.pc = 0x3EB4; return;
            }
            0x5825 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58C1 => {
                g.tick(12); g.set_hl(0x5877);
                g.tick(16); g.push16(0x58C7); g.pc = 0x3168; return;
            }
            0x58C7 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x58CB => {
                g.tick(12); g.set_hl(0x5883);
                g.tick(16); g.push16(0x58D1); g.pc = 0x3168; return;
            }
            0x58D1 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x58D5 => {
                g.tick(12); g.set_hl(0x588F);
                g.tick(16); g.push16(0x58DB); g.pc = 0x3168; return;
            }
            0x58DB => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x58DF => {
                g.tick(12); g.set_hl(0x589B);
                g.tick(16); g.push16(0x58E5); g.pc = 0x3168; return;
            }
            0x58E5 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x58E9 => {
                g.tick(12); g.set_hl(0x58A7);
                g.tick(16); g.push16(0x58EF); g.pc = 0x3168; return;
            }
            0x58EF => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x58F3 => {
                g.tick(12); g.set_hl(0x58B3);
                g.tick(16); g.push16(0x58F9); g.pc = 0x3168; return;
            }
            0x58F9 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5A84 => {
                g.tick(16); g.push16(0x5A87); g.pc = 0x3C29; return;
            }
            0x5A87 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5BA3 => {
                g.tick(16); g.push16(0x5BA6); g.pc = 0x5BB9; return;
            }
            0x5BA6 => {
                g.tick(16); g.push16(0x5BA9); g.pc = 0x3C29; return;
            }
            0x5BA9 => {
                g.tick(12); g.set_hl(0x5D86);
                g.tick(12); g.set_de(0x5C59);
                g.tick(12); g.a = g.read8(0xD647);
                g.tick(16); g.push16(0x5BB5); g.pc = 0x30FC; return;
            }
            0x5BB5 => {
                g.tick(12); g.write8(0xD647, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5BB9 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5BC1;
                if g.should_yield() { return; }
                continue;
            }
            0x5BC1 => {
                g.tick(12); g.set_hl(0x5C03);
                g.tick(16); g.push16(0x5BC7); g.pc = 0x5C0A; return;
            }
            0x5BC7 => {
                g.tick(16); g.push16(0x5BCA); g.pc = 0x5C36; return;
            }
            0x5BCA => {
                g.tick(12); g.a = g.read8(0xD82F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BE0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BD1;
                if g.should_yield() { return; }
                continue;
            }
            0x5BD1 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x54;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0305);
                g.tick(8); g.a = 0x17;
                g.tick(16); g.push16(0x5BDF); g.pc = 0x3EB4; return;
            }
            0x5BDF => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x5BE0;
                if g.should_yield() { return; }
            }
            0x5BE0 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BF3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BE4;
                if g.should_yield() { return; }
                continue;
            }
            0x5BE4 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x54;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x020A);
                g.tick(8); g.a = 0x17;
                g.tick(16); g.push16(0x5BF2); g.pc = 0x3EB4; return;
            }
            0x5BF2 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x5BF3;
                if g.should_yield() { return; }
            }
            0x5BF3 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5BF6;
                if g.should_yield() { return; }
                continue;
            }
            0x5BF6 => {
                g.tick(8); g.a = 0x54;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x060A);
                g.tick(8); g.a = 0x17;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

