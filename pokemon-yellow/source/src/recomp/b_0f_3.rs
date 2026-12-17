// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x0F (part 3).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_0f_5759(g: &mut Gb) {
    loop {
        match g.pc {
            0x5759 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.pc = 0x575B;
                if g.should_yield() { return; }
            }
            0x575B => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCCE2, g.a);
                g.tick(12); g.a = g.read8(0xD071);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5743;
                    return;
                }
                g.tick(8);
                g.pc = 0x576C;
                if g.should_yield() { return; }
                continue;
            }
            0x576C => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5743;
                    return;
                }
                g.tick(8);
                g.pc = 0x576F;
                if g.should_yield() { return; }
                continue;
            }
            0x576F => {
                g.tick(12); g.write8(0xCCDD, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5773 => {
                g.tick(8); g.a = 0xA5;
                g.tick(12);
                g.pc = 0x576F;
                if g.should_yield() { return; }
                continue;
            }
            0x5777 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCC3E, g.a);
                g.tick(12); g.a = g.read8(0xCC2E);
                g.tick(8); g.alu_cp(0x0F);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57A2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5783;
                if g.should_yield() { return; }
                continue;
            }
            0x5783 => {
                g.tick(12); g.a = g.read8(0xCD6A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x579B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5789;
                if g.should_yield() { return; }
                continue;
            }
            0x5789 => {
                g.tick(12); g.a = g.read8(0xCCDC);
                g.tick(8); g.alu_cp(0xA5);
                g.tick(8); g.b = 0x0E;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57A1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5792;
                if g.should_yield() { return; }
                continue;
            }
            0x5792 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57A1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5796;
                if g.should_yield() { return; }
                continue;
            }
            0x5796 => {
                g.tick(12); g.a = g.read8(0xCC2E);
                g.tick(12);
                g.pc = 0x57A2;
                if g.should_yield() { return; }
                continue;
            }
            0x579B => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x57A1;
                if g.should_yield() { return; }
            }
            0x57A1 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.pc = 0x57A2;
                if g.should_yield() { return; }
            }
            0x57A2 => {
                g.tick(12); g.write8(0xCC42, g.a);
                g.tick(12); g.set_hl(0x4B89);
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x57AD); g.pc = 0x3E84; return;
            }
            0x57AD => {
                g.tick(16); g.push16(0x57B0); g.pc = 0x211F; return;
            }
            0x57AF => {
                g.tick(12); g.set_hl(0x64CD);
                g.tick(8); g.e = 0xFA;
                g.tick(8); g.a = 0xCC;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57AD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57B9;
                if g.should_yield() { return; }
                continue;
            }
            0x57B0 => {
                g.tick(16); g.push16(0x57B3); g.pc = 0x1E64; return;
            }
            0x57B3 => {
                g.tick(12); g.a = g.read8(0xCC3E);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57AD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57B9;
                if g.should_yield() { return; }
                continue;
            }
            0x57B9 => {
                g.tick(8); g.b = 0x0A;
                g.pc = 0x57BB;
                if g.should_yield() { return; }
            }
            0x57BB => {
                g.tick(16); g.push16(0x57BE); g.pc = 0x1E64; return;
            }
            0x57BE => {
                g.tick(16); g.push16(0x57C1); g.pc = 0x211F; return;
            }
            0x57C1 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57BB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57C4;
                if g.should_yield() { return; }
                continue;
            }
            0x57C4 => {
                g.tick(8); g.b = 0x0A;
                g.pc = 0x57C6;
                if g.should_yield() { return; }
            }
            0x57C6 => {
                g.tick(16); g.push16(0x57C9); g.pc = 0x1E64; return;
            }
            0x57C9 => {
                g.tick(16); g.push16(0x57CC); g.pc = 0x2149; return;
            }
            0x57CC => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57C6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57CF;
                if g.should_yield() { return; }
                continue;
            }
            0x57CF => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x57D0 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(12); g.a = g.read8(0xCCDC);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x597C;
                    return;
                }
                g.tick(12);
                g.pc = 0x57DA;
                if g.should_yield() { return; }
                continue;
            }
            0x57DA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD05E, g.a);
                g.tick(12); g.write8(0xCCED, g.a);
                g.tick(12); g.write8(0xCCF4, g.a);
                g.tick(8); g.a = 0x0A;
                g.tick(12); g.write8(0xD05A, g.a);
                g.tick(12); g.a = g.read8(0xCD6A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x597C;
                    return;
                }
                g.tick(12);
                g.pc = 0x57F0;
                if g.should_yield() { return; }
                continue;
            }
            0x57F0 => {
                g.tick(16); g.push16(0x57F3); g.pc = 0x5983; return;
            }
            0x57F3 => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x597C;
                    return;
                }
                g.tick(12);
                g.pc = 0x57F6;
                if g.should_yield() { return; }
                continue;
            }
            0x57F6 => {
                g.tick(16); g.push16(0x57F9); g.pc = 0x59C6; return;
            }
            0x57F9 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57FC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57FB;
                if g.should_yield() { return; }
                continue;
            }
            0x57FB => {
                g.tick(4); g.pc = g.hl(); return;
            }
            0x57FC => {
                g.tick(16); g.push16(0x57FF); g.pc = 0x6C44; return;
            }
            0x57FF => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x581B;
                    return;
                }
                g.tick(8);
                g.pc = 0x5806;
                if g.should_yield() { return; }
                continue;
            }
            0x5806 => {
                g.tick(16); g.push16(0x5809); g.pc = 0x5DFA; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_5809(g: &mut Gb) {
    loop {
        match g.pc {
            0x5809 => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x597C;
                    return;
                }
                g.tick(12);
                g.pc = 0x580C;
                if g.should_yield() { return; }
                continue;
            }
            0x580C => {
                g.tick(12); g.a = g.read8(0xCFD2);
                g.tick(8); g.alu_cp(0x27);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x70A7;
                    return;
                }
                g.tick(12);
                g.pc = 0x5814;
                if g.should_yield() { return; }
                continue;
            }
            0x5814 => {
                g.tick(8); g.alu_cp(0x2B);
                g.pc = 0x5816;
                if g.should_yield() { return; }
            }
            0x5816 => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x70A7;
                    return;
                }
                g.tick(12);
                g.pc = 0x5819;
                if g.should_yield() { return; }
                continue;
            }
            0x5819 => {
                g.tick(12);
                g.pc = 0x5822;
                if g.should_yield() { return; }
                continue;
            }
            0x581B => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xEF; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.pc = 0x5822;
                if g.should_yield() { return; }
            }
            0x5822 => {
                g.tick(16); g.push16(0x5825); g.pc = 0x5C67; return;
            }
            0x5825 => {
                g.tick(12); g.set_hl(0x42DB);
                g.tick(12); g.set_de(0xCCDC);
                g.tick(8); g.b = 0x3D;
                g.tick(16); g.push16(0x5830); g.pc = 0x3E84; return;
            }
            0x5830 => {
                g.tick(12); g.a = g.read8(0xCFD2);
                g.tick(12); g.set_hl(0x4000);
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x583C); g.pc = 0x3DA7; return;
            }
            0x583C => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x70A7;
                    return;
                }
                g.tick(12);
                g.pc = 0x583F;
                if g.should_yield() { return; }
                continue;
            }
            0x583F => {
                g.tick(12); g.a = g.read8(0xCFD2);
                g.tick(12); g.set_hl(0x4049);
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x584B); g.pc = 0x3DA7; return;
            }
            0x584B => {
                if g.flag_c() {
                    g.tick(16); g.push16(0x584E); g.pc = 0x70A7; return;
                }
                g.tick(12);
                g.pc = 0x584E;
                if g.should_yield() { return; }
                continue;
            }
            0x584E => {
                g.tick(12); g.a = g.read8(0xCFD2);
                g.tick(12); g.set_hl(0x4011);
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x585A); g.pc = 0x3DA7; return;
            }
            0x585A => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5874;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x585D;
                if g.should_yield() { return; }
                continue;
            }
            0x585D => {
                g.tick(16); g.push16(0x5860); g.pc = 0x6195; return;
            }
            0x5860 => {
                g.tick(16); g.push16(0x5863); g.pc = 0x6205; return;
            }
            0x5863 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5877;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5865;
                if g.should_yield() { return; }
                continue;
            }
            0x5865 => {
                g.tick(16); g.push16(0x5868); g.pc = 0x5F41; return;
            }
            0x5868 => {
                g.tick(16); g.push16(0x586B); g.pc = 0x60D7; return;
            }
            0x586B => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x58BD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x586E;
                if g.should_yield() { return; }
                continue;
            }
            0x586E => {
                g.tick(16); g.push16(0x5871); g.pc = 0x6517; return;
            }
            0x5871 => {
                g.tick(16); g.push16(0x5874); g.pc = 0x680D; return;
            }
            0x5874 => {
                g.tick(16); g.push16(0x5877); g.pc = 0x66F1; return;
            }
            0x5877 => {
                g.tick(12); g.a = g.read8(0xD05E);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5886;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x587D;
                if g.should_yield() { return; }
                continue;
            }
            0x587D => {
                g.tick(12); g.a = g.read8(0xCFD2);
                g.tick(8); g.alu_sub(0x07);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5890;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5884;
                if g.should_yield() { return; }
                continue;
            }
            0x5884 => {
                g.tick(12);
                g.pc = 0x58BD;
                if g.should_yield() { return; }
                continue;
            }
            0x5886 => {
                g.tick(12); g.a = g.read8(0xCFD2);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = 0x04;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5890;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x588E;
                if g.should_yield() { return; }
                continue;
            }
            0x588E => {
                g.tick(8); g.a = 0x05;
                g.pc = 0x5890;
                if g.should_yield() { return; }
            }
            0x5890 => {
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD062);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                g.tick(12); g.set_hl(0x5816);
                g.tick(8); g.b = 0x1E;
                if !g.flag_z() {
                    g.tick(16); g.push16(0x589E); g.pc = 0x3E84; return;
                }
                g.tick(12);
                g.pc = 0x589E;
                if g.should_yield() { return; }
                continue;
            }
            0x589E => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(12); g.a = g.read8(0xCFD1);
                g.tick(16); g.push16(0x58A8); g.pc = 0x7093; return;
            }
            0x58A8 => {
                g.tick(16); g.push16(0x58AB); g.pc = 0x705F; return;
            }
            0x58AB => {
                g.tick(16); g.push16(0x58AE); g.pc = 0x4E25; return;
            }
            0x58AE => {
                g.tick(12); g.a = g.read8(0xD062);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                g.tick(12); g.set_hl(0x58B2);
                g.tick(8); g.b = 0x1E;
                if !g.flag_z() {
                    g.tick(16); g.push16(0x58BB); g.pc = 0x3E84; return;
                }
                g.tick(12);
                g.pc = 0x58BB;
                if g.should_yield() { return; }
                continue;
            }
            0x58BB => {
                g.tick(12);
                g.pc = 0x58D8;
                return;
            }
            0x58BD => {
                g.tick(8); g.c = 0x1E;
                g.tick(16); g.push16(0x58C2); g.pc = 0x372F; return;
            }
            0x58C2 => {
                g.tick(12); g.a = g.read8(0xCFD2);
                g.tick(8); g.alu_cp(0x2B);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58CF;
                    return;
                }
                g.tick(8);
                g.pc = 0x58C9;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_58c8(g: &mut Gb) {
    loop {
        match g.pc {
            0x58C8 => {
                g.tick(8); g.b = 0xFE;
                g.tick(4); g.op_daa();
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58CF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58CD;
                if g.should_yield() { return; }
                continue;
            }
            0x58C9 => {
                g.tick(8); g.alu_cp(0x27);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58CF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58CD;
                if g.should_yield() { return; }
                continue;
            }
            0x58CD => {
                g.tick(12);
                g.pc = 0x58D8;
                if g.should_yield() { return; }
                continue;
            }
            0x58CF => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(8); g.a = 0xA7;
                g.tick(16); g.push16(0x58D8); g.pc = 0x7093; return;
            }
            0x58D8 => {
                g.tick(12); g.a = g.read8(0xCFD2);
                g.tick(8); g.alu_cp(0x09);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58EC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58DF;
                if g.should_yield() { return; }
                continue;
            }
            0x58DF => {
                g.tick(16); g.push16(0x58E2); g.pc = 0x646F; return;
            }
            0x58E2 => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x597C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x58E5;
                if g.should_yield() { return; }
                continue;
            }
            0x58E5 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCCED, g.a);
                g.tick(16);
                g.pc = 0x580C;
                return;
            }
            0x58EC => {
                g.tick(8); g.alu_cp(0x53);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58F6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58F0;
                if g.should_yield() { return; }
                continue;
            }
            0x58F0 => {
                g.tick(16); g.push16(0x58F3); g.pc = 0x64BA; return;
            }
            0x58F3 => {
                g.tick(16);
                g.pc = 0x580C;
                return;
            }
            0x58F6 => {
                g.tick(12); g.a = g.read8(0xCFD2);
                g.tick(12); g.set_hl(0x4014);
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x5902); g.pc = 0x3DA7; return;
            }
            0x5902 => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x70A7;
                    return;
                }
                g.tick(12);
                g.pc = 0x5905;
                if g.should_yield() { return; }
                continue;
            }
            0x5905 => {
                g.tick(12); g.a = g.read8(0xD05E);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5918;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x590B;
                if g.should_yield() { return; }
                continue;
            }
            0x590B => {
                g.tick(16); g.push16(0x590E); g.pc = 0x5D54; return;
            }
            0x590E => {
                g.tick(12); g.a = g.read8(0xCFD2);
                g.tick(8); g.alu_cp(0x07);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x592B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5915;
                if g.should_yield() { return; }
                continue;
            }
            0x5915 => {
                g.tick(16);
                g.pc = 0x597C;
                if g.should_yield() { return; }
                continue;
            }
            0x5918 => {
                g.tick(16); g.push16(0x591B); g.pc = 0x6251; return;
            }
            0x591B => {
                g.tick(16); g.push16(0x591E); g.pc = 0x5DCE; return;
            }
            0x591E => {
                g.tick(12); g.set_hl(0x7D25);
                g.tick(8); g.b = 0x0B;
                g.tick(16); g.push16(0x5926); g.pc = 0x3E84; return;
            }
            0x5926 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCCF4, g.a);
                g.pc = 0x592B;
                if g.should_yield() { return; }
            }
            0x592B => {
                g.tick(12); g.a = g.read8(0xCFD2);
                g.tick(12); g.set_hl(0x4030);
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x5937); g.pc = 0x3DA7; return;
            }
            0x5937 => {
                if g.flag_c() {
                    g.tick(16); g.push16(0x593A); g.pc = 0x70A7; return;
                }
                g.tick(12);
                g.pc = 0x593A;
                if g.should_yield() { return; }
                continue;
            }
            0x593A => {
                g.tick(12); g.set_hl(0xCFE5);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5941;
                if g.should_yield() { return; }
                continue;
            }
            0x5941 => {
                g.tick(16); g.push16(0x5944); g.pc = 0x6428; return;
            }
            0x5944 => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5961;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x594B;
                if g.should_yield() { return; }
                continue;
            }
            0x594B => {
                g.tick(12); g.a = g.read8(0xD069);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD069, g.a);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5886;
                    return;
                }
                g.tick(12);
                g.pc = 0x5955;
                if g.should_yield() { return; }
                continue;
            }
            0x5955 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFB; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5977);
                g.tick(16); g.push16(0x595D); g.pc = 0x3C36; return;
            }
            0x595D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD073, g.a);
                g.pc = 0x5961;
                if g.should_yield() { return; }
            }
            0x5961 => {
                g.tick(12); g.a = g.read8(0xCFD2);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x597C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5968;
                if g.should_yield() { return; }
                continue;
            }
            0x5968 => {
                g.tick(12); g.set_hl(0x403B);
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x5971); g.pc = 0x3DA7; return;
            }
            0x5971 => {
                if !g.flag_c() {
                    g.tick(16); g.push16(0x5974); g.pc = 0x70A7; return;
                }
                g.tick(12);
                g.pc = 0x5974;
                if g.should_yield() { return; }
                continue;
            }
            0x5974 => {
                g.tick(16);
                g.pc = 0x597C;
                if g.should_yield() { return; }
                continue;
            }
            0x597C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(8); g.b = 0x01;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5983 => {
                g.tick(16); g.push16(0x5986); g.pc = 0x59AC; return;
            }
            0x5986 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5987;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_5987(g: &mut Gb) {
    loop {
        match g.pc {
            0x5987 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x599A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x598C;
                if g.should_yield() { return; }
                continue;
            }
            0x598C => {
                g.tick(12); g.a = g.read8(0xD017);
                g.tick(8); g.alu_and(0x27);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5992;
                if g.should_yield() { return; }
                continue;
            }
            0x5992 => {
                g.tick(12); g.set_hl(0x59A2);
                g.tick(16); g.push16(0x5998); g.pc = 0x3C36; return;
            }
            0x5998 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x599A => {
                g.tick(12); g.set_hl(0x59A7);
                g.tick(16); g.push16(0x59A0); g.pc = 0x3C36; return;
            }
            0x59A0 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59A2 => {
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x59A7;
                if g.should_yield() { return; }
            }
            0x59A7 => {
                g.tick(4); g.op_rla();
                g.tick(16); g.push16(0x59AB); g.pc = 0x2777; return;
            }
            0x59AB => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x59AC;
                if g.should_yield() { return; }
            }
            0x59AC => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x59B1;
                if g.should_yield() { return; }
                continue;
            }
            0x59B1 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x8E);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x59C2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59B8;
                if g.should_yield() { return; }
                continue;
            }
            0x59B8 => {
                g.tick(8); g.alu_cp(0x95);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x59C2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59BC;
                if g.should_yield() { return; }
                continue;
            }
            0x59BC => {
                g.tick(8); g.b = 0x48;
                g.tick(16); g.push16(0x59C1); g.pc = 0x3422; return;
            }
            0x59C1 => {
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x59C2;
                if g.should_yield() { return; }
                continue;
            }
            0x59C2 => {
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59C6 => {
                g.tick(12); g.set_hl(0xD017);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x07);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59F6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59CE;
                if g.should_yield() { return; }
                continue;
            }
            0x59CE => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD017, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59E6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59D5;
                if g.should_yield() { return; }
                continue;
            }
            0x59D5 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(8); g.a = 0xBC;
                g.tick(16); g.push16(0x59DE); g.pc = 0x7093; return;
            }
            0x59DE => {
                g.tick(12); g.set_hl(0x5BAF);
                g.tick(16); g.push16(0x59E4); g.pc = 0x3C36; return;
            }
            0x59E4 => {
                g.tick(12);
                g.pc = 0x59EC;
                if g.should_yield() { return; }
                continue;
            }
            0x59E6 => {
                g.tick(12); g.set_hl(0x5BB4);
                g.tick(16); g.push16(0x59EC); g.pc = 0x3C36; return;
            }
            0x59EC => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCCF1, g.a);
                g.tick(12); g.set_hl(0x597C);
                g.tick(16);
                g.pc = 0x5BA9;
                return;
            }
            0x59F6 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A0A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59FA;
                if g.should_yield() { return; }
                continue;
            }
            0x59FA => {
                g.tick(12); g.set_hl(0x5BB9);
                g.tick(16); g.push16(0x5A00); g.pc = 0x3C36; return;
            }
            0x5A00 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCCF1, g.a);
                g.tick(12); g.set_hl(0x597C);
                g.tick(16);
                g.pc = 0x5BA9;
                return;
            }
            0x5A0A => {
                g.tick(12); g.a = g.read8(0xD066);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5A1E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5A12;
                if g.should_yield() { return; }
                continue;
            }
            0x5A12 => {
                g.tick(12); g.set_hl(0x5BF5);
                g.tick(16); g.push16(0x5A18); g.pc = 0x3C36; return;
            }
            0x5A18 => {
                g.tick(12); g.set_hl(0x597C);
                g.tick(16);
                g.pc = 0x5BA9;
                return;
            }
            0x5A1E => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(3, v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5A34;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5A26;
                if g.should_yield() { return; }
                continue;
            }
            0x5A26 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xF7; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5BC3);
                g.tick(16); g.push16(0x5A2E); g.pc = 0x3C36; return;
            }
            0x5A2E => {
                g.tick(12); g.set_hl(0x597C);
                g.tick(16);
                g.pc = 0x5BA9;
                return;
            }
            0x5A34 => {
                g.tick(12); g.set_hl(0xD062);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A49;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5A3B;
                if g.should_yield() { return; }
                continue;
            }
            0x5A3B => {
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5BC8);
                g.tick(16); g.push16(0x5A43); g.pc = 0x3C36; return;
            }
            0x5A43 => {
                g.tick(12); g.set_hl(0x597C);
                g.tick(16);
                g.pc = 0x5BA9;
                return;
            }
            0x5A49 => {
                g.tick(12); g.set_hl(0xD06C);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A60;
                    return;
                }
                g.tick(8);
                g.pc = 0x5A50;
                if g.should_yield() { return; }
                continue;
            }
            0x5A50 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_and(0x0F);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A60;
                    return;
                }
                g.tick(8);
                g.pc = 0x5A56;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_5a56(g: &mut Gb) {
    loop {
        match g.pc {
            0x5A56 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xCCEE, g.a);
                g.tick(12); g.set_hl(0x5BCD);
                g.tick(16); g.push16(0x5A60); g.pc = 0x3C36; return;
            }
            0x5A60 => {
                g.tick(12); g.a = g.read8(0xD061);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5A9B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5A66;
                if g.should_yield() { return; }
                continue;
            }
            0x5A66 => {
                g.tick(12); g.set_hl(0xD06A);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A79;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5A6C;
                if g.should_yield() { return; }
                continue;
            }
            0x5A6C => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5BDC);
                g.tick(16); g.push16(0x5A77); g.pc = 0x3C36; return;
            }
            0x5A77 => {
                g.tick(12);
                g.pc = 0x5A9B;
                if g.should_yield() { return; }
                continue;
            }
            0x5A79 => {
                g.tick(12); g.set_hl(0x5BD2);
                g.tick(16); g.push16(0x5A7F); g.pc = 0x3C36; return;
            }
            0x5A7F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(8); g.a = 0xBE;
                g.tick(16); g.push16(0x5A88); g.pc = 0x7093; return;
            }
            0x5A88 => {
                g.tick(16); g.push16(0x5A8B); g.pc = 0x7027; return;
            }
            0x5A8B => {
                g.tick(8); g.alu_cp(0x80);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5A9B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5A8F;
                if g.should_yield() { return; }
                continue;
            }
            0x5A8F => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x80);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5A99); g.pc = 0x5C1F; return;
            }
            0x5A99 => {
                g.tick(12);
                g.pc = 0x5AC4;
                if g.should_yield() { return; }
                continue;
            }
            0x5A9B => {
                g.tick(12); g.a = g.read8(0xCCEE);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5AB0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5AA1;
                if g.should_yield() { return; }
                continue;
            }
            0x5AA1 => {
                g.tick(12); g.set_hl(0xCCDC);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5AB0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5AA7;
                if g.should_yield() { return; }
                continue;
            }
            0x5AA7 => {
                g.tick(16); g.push16(0x5AAA); g.pc = 0x5BFA; return;
            }
            0x5AAA => {
                g.tick(12); g.set_hl(0x597C);
                g.tick(16);
                g.pc = 0x5BA9;
                return;
            }
            0x5AB0 => {
                g.tick(12); g.set_hl(0xD017);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5AE7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5AB7;
                if g.should_yield() { return; }
                continue;
            }
            0x5AB7 => {
                g.tick(16); g.push16(0x5ABA); g.pc = 0x7027; return;
            }
            0x5ABA => {
                g.tick(8); g.alu_cp(0x3F);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5AE7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5ABE;
                if g.should_yield() { return; }
                continue;
            }
            0x5ABE => {
                g.tick(12); g.set_hl(0x5BBE);
                g.tick(16); g.push16(0x5AC4); g.pc = 0x3C36; return;
            }
            0x5AC4 => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0xCC);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xCFD2);
                g.tick(8); g.alu_cp(0x2B);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5AD8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5AD2;
                if g.should_yield() { return; }
                continue;
            }
            0x5AD2 => {
                g.tick(8); g.alu_cp(0x27);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5AD8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5AD6;
                if g.should_yield() { return; }
                continue;
            }
            0x5AD6 => {
                g.tick(12);
                g.pc = 0x5AE1;
                if g.should_yield() { return; }
                continue;
            }
            0x5AD8 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(8); g.a = 0xA7;
                g.tick(16); g.push16(0x5AE1); g.pc = 0x7093; return;
            }
            0x5AE1 => {
                g.tick(12); g.set_hl(0x597C);
                g.tick(16);
                g.pc = 0x5BA9;
                return;
            }
            0x5AE7 => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B42;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5AEE;
                if g.should_yield() { return; }
                continue;
            }
            0x5AEE => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFD1, g.a);
                g.tick(12); g.set_hl(0xD0D6);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(12); g.set_hl(0xD074);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD069);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B0D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B07;
                if g.should_yield() { return; }
                continue;
            }
            0x5B07 => {
                g.tick(12); g.set_hl(0x597C);
                g.tick(16);
                g.pc = 0x5BA9;
                return;
            }
            0x5B0D => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5BE6);
                g.tick(16); g.push16(0x5B18); g.pc = 0x3C36; return;
            }
            0x5B18 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCFD3, g.a);
                g.tick(12); g.set_hl(0xD074);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.write8(0xD0D7, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_rl(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD0D6, g.a);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B34;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B2F;
                if g.should_yield() { return; }
                continue;
            }
            0x5B2F => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD05E, g.a);
                g.pc = 0x5B34;
                if g.should_yield() { return; }
            }
            0x5B34 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x75;
                g.tick(12); g.write8(0xCFD1, g.a);
                g.tick(12); g.set_hl(0x5877);
                g.tick(16);
                g.pc = 0x5BA9;
                return;
            }
            0x5B42 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B71;
                    return;
                }
                g.tick(8);
                g.pc = 0x5B46;
                if g.should_yield() { return; }
                continue;
            }
            0x5B46 => {
                g.tick(8); g.a = 0x25;
                g.tick(12); g.write8(0xCFD1, g.a);
                g.tick(12); g.set_hl(0x5BEB);
                g.tick(16); g.push16(0x5B51); g.pc = 0x3C36; return;
            }
            0x5B51 => {
                g.tick(12); g.set_hl(0xD069);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(12); g.set_hl(0x584E);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5BA9;
                    return;
                }
                g.tick(12);
                g.pc = 0x5B5B;
                if g.should_yield() { return; }
                continue;
            }
            0x5B5B => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD061);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5B66); g.pc = 0x7027; return;
            }
            0x5B66 => {
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD06A, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16);
                g.pc = 0x5BA9;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_5b71(g: &mut Gb) {
    loop {
        match g.pc {
            0x5B71 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5B8C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5B76;
                if g.should_yield() { return; }
                continue;
            }
            0x5B76 => {
                g.tick(12); g.set_hl(0x5BF0);
                g.tick(16); g.push16(0x5B7C); g.pc = 0x3C36; return;
            }
            0x5B7C => {
                g.tick(12); g.a = g.read8(0xD069);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD069, g.a);
                g.tick(12); g.set_hl(0x5886);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5BA9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5B89;
                if g.should_yield() { return; }
                continue;
            }
            0x5B89 => {
                g.tick(16);
                g.pc = 0x5BA9;
                if g.should_yield() { return; }
                continue;
            }
            0x5B8C => {
                g.tick(12); g.a = g.read8(0xD062);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5BAB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5B94;
                if g.should_yield() { return; }
                continue;
            }
            0x5B94 => {
                g.tick(8); g.a = 0x63;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x5B9C); g.pc = 0x2F4D; return;
            }
            0x5B9C => {
                g.tick(16); g.push16(0x5B9F); g.pc = 0x3813; return;
            }
            0x5B9F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFD2, g.a);
                g.tick(12); g.set_hl(0x5822);
                g.tick(16);
                g.pc = 0x5BA9;
                if g.should_yield() { return; }
                continue;
            }
            0x5BA9 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5BAB => {
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5BB4 => {
                g.tick(4); g.op_rla();
                g.tick(8); g.alu_cp(0x77);
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x5BB9;
                if g.should_yield() { return; }
            }
            0x5BB6 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x5BB9;
                if g.should_yield() { return; }
            }
            0x5BB9 => {
                g.tick(4); g.op_rla();
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); g.op_rla();
                g.tick(8); g.e = 0x78;
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x5BC3;
                if g.should_yield() { return; }
            }
            0x5BC3 => {
                g.tick(4); g.op_rla();
                g.tick(8); g.sp = g.sp.wrapping_add(1);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x5BC8;
                if g.should_yield() { return; }
            }
            0x5BC8 => {
                g.tick(4); g.op_rla();
                g.tick(4);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x5BCD;
                if g.should_yield() { return; }
            }
            0x5BCD => {
                g.tick(4); g.op_rla();
                g.tick(4);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.b; g.l = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.d; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); g.op_rla();
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); g.op_rla();
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x2778;
                    return;
                }
                g.tick(12);
                g.pc = 0x5BEF;
                if g.should_yield() { return; }
                continue;
            }
            0x5BEF => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); g.op_rla();
                g.tick(8); g.push16(0x5BF2); g.pc = 0x0028; return;
            }
            0x5BF2 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x5BF5;
                if g.should_yield() { return; }
            }
            0x5BF5 => {
                g.tick(4); g.op_rla();
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x5BFA;
                if g.should_yield() { return; }
            }
            0x5BFA => {
                g.tick(12); g.set_hl(0xCCDC);
                g.tick(12); g.set_de(0xD061);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C09;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C05;
                if g.should_yield() { return; }
                continue;
            }
            0x5C05 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.set_de(0xD066);
                g.pc = 0x5C09;
                if g.should_yield() { return; }
            }
            0x5C09 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8);
                g.a = g.a & 0xEF;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x5C14); g.pc = 0x2F4D; return;
            }
            0x5C14 => {
                g.tick(12); g.set_hl(0x5C1A);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x5C1F => {
                g.tick(12); g.set_hl(0x5BD7);
                g.tick(16); g.push16(0x5C25); g.pc = 0x3C36; return;
            }
            0x5C25 => {
                g.tick(12); g.set_hl(0xCFF7);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD026);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD027);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCFD2);
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD05D, g.a);
                g.tick(8); g.a = 0x28;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5C47); g.pc = 0x5F41; return;
            }
            0x5C47 => {
                g.tick(16); g.push16(0x5C4A); g.pc = 0x60D7; return;
            }
            0x5C4A => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCFF8);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(16); g.push16(0x5C5E); g.pc = 0x7093; return;
            }
            0x5C5E => {
                g.tick(16); g.push16(0x5C61); g.pc = 0x4E25; return;
            }
            0x5C61 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(16);
                g.pc = 0x6372;
                return;
            }
            0x5C67 => {
                g.tick(12); g.set_hl(0x5C6D);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x5C72 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.a = g.read8(0xCFD1);
                g.tick(12); g.set_hl(0xCCF1);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C83;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C7D;
                if g.should_yield() { return; }
                continue;
            }
            0x5C7D => {
                g.tick(12); g.a = g.read8(0xCFCB);
                g.tick(12); g.set_hl(0xCCF2);
                g.pc = 0x5C83;
                if g.should_yield() { return; }
            }
            0x5C83 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x5C8A); g.pc = 0x5CF7; return;
            }
            0x5C8A => {
                g.tick(12); g.a = g.read8(0xCCED);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0x5CA6);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5C92;
                if g.should_yield() { return; }
                continue;
            }
            0x5C92 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.alu_cp(0x03);
                g.tick(12); g.set_hl(0x5CA6);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5C9B;
                if g.should_yield() { return; }
                continue;
            }
            0x5C9B => {
                g.tick(12); g.set_hl(0x5C9F);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_5ca4(g: &mut Gb) {
    loop {
        match g.pc {
            0x5CA4 => {
                g.tick(12);
                g.pc = 0x5CAB;
                if g.should_yield() { return; }
                continue;
            }
            0x5CAB => {
                g.tick(12); g.a = g.read8(0xCCED);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5CBA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5CB1;
                if g.should_yield() { return; }
                continue;
            }
            0x5CB1 => {
                g.tick(12); g.set_hl(0x5CB5);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5CBA => {
                g.tick(12); g.set_hl(0x5CBE);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5CC3 => {
                g.tick(12); g.set_hl(0x5CD4);
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5CF7 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x5D15);
                g.pc = 0x5D01;
                if g.should_yield() { return; }
            }
            0x5D01 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D0F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D06;
                if g.should_yield() { return; }
                continue;
            }
            0x5D06 => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D0F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D09;
                if g.should_yield() { return; }
                continue;
            }
            0x5D09 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D01;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D0C;
                if g.should_yield() { return; }
                continue;
            }
            0x5D0C => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x5D01;
                if g.should_yield() { return; }
                continue;
            }
            0x5D0F => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D54 => {
                g.tick(12); g.set_de(0xCFD2);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D5F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D5C;
                if g.should_yield() { return; }
                continue;
            }
            0x5D5C => {
                g.tick(12); g.set_de(0xCFCC);
                g.pc = 0x5D5F;
                if g.should_yield() { return; }
            }
            0x5D5F => {
                g.tick(12); g.set_hl(0x5DC9);
                g.tick(12); g.a = g.read8(0xD05A);
                g.tick(8); g.alu_and(0x7F);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D76;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D69;
                if g.should_yield() { return; }
                continue;
            }
            0x5D69 => {
                g.tick(12); g.set_hl(0x5DB4);
                g.tick(12); g.a = g.read8(0xD05D);
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D76;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D73;
                if g.should_yield() { return; }
                continue;
            }
            0x5D73 => {
                g.tick(12); g.set_hl(0x5DBE);
                g.pc = 0x5D76;
                if g.should_yield() { return; }
            }
            0x5D76 => {
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x5D7A); g.pc = 0x3C36; return;
            }
            0x5D7A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD05D, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x2D);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5D83;
                if g.should_yield() { return; }
                continue;
            }
            0x5D83 => {
                g.tick(12); g.set_hl(0xD0D6);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D9C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D9A;
                if g.should_yield() { return; }
                continue;
            }
            0x5D9A => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x5D9C;
                if g.should_yield() { return; }
            }
            0x5D9C => {
                g.tick(12); g.set_hl(0x5DB9);
                g.tick(16); g.push16(0x5DA2); g.pc = 0x3C36; return;
            }
            0x5DA2 => {
                g.tick(8); g.b = 0x04;
                g.tick(8); g.a = 0x24;
                g.tick(16); g.push16(0x5DA9); g.pc = 0x3EB4; return;
            }
            0x5DA9 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5DB1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5DAE;
                if g.should_yield() { return; }
                continue;
            }
            0x5DAE => {
                g.tick(16);
                g.pc = 0x6372;
                return;
            }
            0x5DB1 => {
                g.tick(16);
                g.pc = 0x62B4;
                return;
            }
            0x5DC3 => {
                g.tick(12); g.set_hl(0x5DC9);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x5DCE => {
                g.tick(12); g.a = g.read8(0xD05D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5DE7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5DD4;
                if g.should_yield() { return; }
                continue;
            }
            0x5DD4 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(12); g.set_hl(0x5DEC);
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(16); g.push16(0x5DE3); g.pc = 0x3C36; return;
            }
            0x5DE3 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD05D, g.a);
                g.pc = 0x5DE7;
                if g.should_yield() { return; }
            }
            0x5DE7 => {
                g.tick(8); g.c = 0x14;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x5DFA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCCED, g.a);
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E09;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E05;
                if g.should_yield() { return; }
                continue;
            }
            0x5E05 => {
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E09 => {
                g.tick(12); g.set_hl(0xD176);
                g.tick(12); g.set_bc(0x002C);
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(16); g.push16(0x5E15); g.pc = 0x3A74; return;
            }
            0x5E15 => {
                g.tick(12); g.a = g.read8(0xD358);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E23;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E1B;
                if g.should_yield() { return; }
                continue;
            }
            0x5E1B => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD359);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5F22;
                    return;
                }
                g.tick(12);
                g.pc = 0x5E23;
                if g.should_yield() { return; }
                continue;
            }
            0x5E23 => {
                g.tick(12); g.set_hl(0xD355);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                g.tick(8); g.a = 0x65;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E40;
                    return;
                }
                g.tick(8);
                g.pc = 0x5E2C;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_5e2c(g: &mut Gb) {
    loop {
        match g.pc {
            0x5E2C => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8); g.a = 0x46;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E40;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E32;
                if g.should_yield() { return; }
                continue;
            }
            0x5E32 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(3, v_t);
                g.tick(8); g.a = 0x32;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E40;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E38;
                if g.should_yield() { return; }
                continue;
            }
            0x5E38 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(1, v_t);
                g.tick(8); g.a = 0x1E;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E40;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E3E;
                if g.should_yield() { return; }
                continue;
            }
            0x5E3E => {
                g.tick(8); g.a = 0x0A;
                g.pc = 0x5E40;
                if g.should_yield() { return; }
            }
            0x5E40 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xD021);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5E4C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E4A;
                if g.should_yield() { return; }
                continue;
            }
            0x5E4A => {
                g.tick(8); g.b = 0xFF;
                g.pc = 0x5E4C;
                if g.should_yield() { return; }
            }
            0x5E4C => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5F22;
                    return;
                }
                g.tick(12);
                g.pc = 0x5E51;
                if g.should_yield() { return; }
                continue;
            }
            0x5E51 => {
                g.tick(16); g.push16(0x5E54); g.pc = 0x7027; return;
            }
            0x5E54 => {
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5E51;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E59;
                if g.should_yield() { return; }
                continue;
            }
            0x5E59 => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5F22;
                    return;
                }
                g.tick(12);
                g.pc = 0x5E5D;
                if g.should_yield() { return; }
                continue;
            }
            0x5E5D => {
                g.tick(16); g.push16(0x5E60); g.pc = 0x7027; return;
            }
            0x5E60 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5E5D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E63;
                if g.should_yield() { return; }
                continue;
            }
            0x5E63 => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5EB1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E66;
                if g.should_yield() { return; }
                continue;
            }
            0x5E66 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16); g.push16(0x5E6C); g.pc = 0x7027; return;
            }
            0x5E6C => {
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5E80;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E71;
                if g.should_yield() { return; }
                continue;
            }
            0x5E71 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5E92;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E74;
                if g.should_yield() { return; }
                continue;
            }
            0x5E74 => {
                g.tick(12); g.set_hl(0x5F32);
                g.tick(16); g.push16(0x5E7A); g.pc = 0x3C36; return;
            }
            0x5E7A => {
                g.tick(16); g.push16(0x5E7D); g.pc = 0x5C1F; return;
            }
            0x5E7D => {
                g.tick(16);
                g.pc = 0x5F26;
                return;
            }
            0x5E80 => {
                g.tick(16); g.push16(0x5E83); g.pc = 0x7027; return;
            }
            0x5E83 => {
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x07);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E80;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E8A;
                if g.should_yield() { return; }
                continue;
            }
            0x5E8A => {
                g.tick(12); g.write8(0xD017, g.a);
                g.tick(12); g.set_hl(0x5F2D);
                g.tick(12);
                g.pc = 0x5EAC;
                if g.should_yield() { return; }
                continue;
            }
            0x5E92 => {
                g.tick(16); g.push16(0x5E95); g.pc = 0x7027; return;
            }
            0x5E95 => {
                g.tick(8); g.alu_and(0x03);
                g.tick(12); g.set_hl(0x5F28);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EAC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E9D;
                if g.should_yield() { return; }
                continue;
            }
            0x5E9D => {
                g.tick(12); g.set_hl(0x5F32);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EAC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EA3;
                if g.should_yield() { return; }
                continue;
            }
            0x5EA3 => {
                g.tick(12); g.set_hl(0x5F37);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EAC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EA9;
                if g.should_yield() { return; }
                continue;
            }
            0x5EA9 => {
                g.tick(12); g.set_hl(0x5F3C);
                g.pc = 0x5EAC;
                if g.should_yield() { return; }
            }
            0x5EAC => {
                g.tick(16); g.push16(0x5EAF); g.pc = 0x3C36; return;
            }
            0x5EAF => {
                g.tick(12);
                g.pc = 0x5F26;
                return;
            }
            0x5EB1 => {
                g.tick(12); g.a = g.read8(0xD01C);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E92;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EB7;
                if g.should_yield() { return; }
                continue;
            }
            0x5EB7 => {
                g.tick(12); g.a = g.read8(0xCCEE);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E92;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EBD;
                if g.should_yield() { return; }
                continue;
            }
            0x5EBD => {
                g.tick(12); g.a = g.read8(0xCCDC);
                g.tick(8); g.alu_cp(0xA5);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E92;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EC4;
                if g.should_yield() { return; }
                continue;
            }
            0x5EC4 => {
                g.tick(12); g.set_hl(0xD02C);
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_and(0x3F);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_and(0x3F);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_and(0x3F);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x3F);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x3F);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E92;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EEB;
                if g.should_yield() { return; }
                continue;
            }
            0x5EEB => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCCED, g.a);
                g.tick(12); g.a = g.read8(0xCC28);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x5EF8;
                if g.should_yield() { return; }
            }
            0x5EF8 => {
                g.tick(16); g.push16(0x5EFB); g.pc = 0x7027; return;
            }
            0x5EFB => {
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5EF8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F00;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

