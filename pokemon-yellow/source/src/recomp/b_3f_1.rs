// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x3F (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_3f_4bab(g: &mut Gb) {
    loop {
        match g.pc {
            0x4BAB => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4BAC => {
                g.tick(12); g.set_bc(0xC1F0);
                g.tick(12); g.set_hl(0x0104);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BD7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BBB;
                if g.should_yield() { return; }
                continue;
            }
            0x4BBB => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4BCA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BBD;
                if g.should_yield() { return; }
                continue;
            }
            0x4BBD => {
                g.tick(16); g.push16(0x4BC0); g.pc = 0x4C01; return;
            }
            0x4BC0 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4BC6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BC2;
                if g.should_yield() { return; }
                continue;
            }
            0x4BC2 => {
                g.tick(8); g.a = 0x05;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4BC6 => {
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4BCA => {
                g.tick(16); g.push16(0x4BCD); g.pc = 0x4C01; return;
            }
            0x4BCD => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4BD3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BCF;
                if g.should_yield() { return; }
                continue;
            }
            0x4BCF => {
                g.tick(8); g.a = 0x06;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4BD3 => {
                g.tick(8); g.a = 0x02;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4BD7 => {
                g.tick(12); g.set_hl(0x0105);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BFF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BE3;
                if g.should_yield() { return; }
                continue;
            }
            0x4BE3 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4BF2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BE5;
                if g.should_yield() { return; }
                continue;
            }
            0x4BE5 => {
                g.tick(16); g.push16(0x4BE8); g.pc = 0x4C01; return;
            }
            0x4BE8 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4BEE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BEA;
                if g.should_yield() { return; }
                continue;
            }
            0x4BEA => {
                g.tick(8); g.a = 0x08;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4BEE => {
                g.tick(8); g.a = 0x04;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4BF2 => {
                g.tick(16); g.push16(0x4BF5); g.pc = 0x4C01; return;
            }
            0x4BF5 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4BFB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BF7;
                if g.should_yield() { return; }
                continue;
            }
            0x4BF7 => {
                g.tick(8); g.a = 0x07;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4BFB => {
                g.tick(8); g.a = 0x03;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4BFF => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C01 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4C05;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C03;
                if g.should_yield() { return; }
                continue;
            }
            0x4C03 => {
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x4C05;
                if g.should_yield() { return; }
            }
            0x4C05 => {
                g.tick(8); g.alu_cp(0x02);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C08 => {
                g.tick(16); g.push16(0x4C0B); g.pc = 0x4C23; return;
            }
            0x4C0B => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4C0C;
                if g.should_yield() { return; }
                continue;
            }
            0x4C0C => {
                g.tick(12); g.a = g.read8(0xD735);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C1B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C13;
                if g.should_yield() { return; }
                continue;
            }
            0x4C13 => {
                g.tick(16); g.push16(0x4C16); g.pc = 0x4C42; return;
            }
            0x4C16 => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4C17;
                if g.should_yield() { return; }
                continue;
            }
            0x4C17 => {
                g.tick(16); g.push16(0x4C1A); g.pc = 0x4B94; return;
            }
            0x4C1A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C1B => {
                g.tick(16); g.push16(0x4C1E); g.pc = 0x4C64; return;
            }
            0x4C1E => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4C1F;
                if g.should_yield() { return; }
                continue;
            }
            0x4C1F => {
                g.tick(16); g.push16(0x4C22); g.pc = 0x4B94; return;
            }
            0x4C21 => {
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.pc = 0x4C22;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_4c22(g: &mut Gb) {
    loop {
        match g.pc {
            0x4C22 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C23 => {
                g.tick(12); g.a = g.read8(0xD42F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C40;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C2A;
                if g.should_yield() { return; }
                continue;
            }
            0x4C2A => {
                g.tick(12); g.a = g.read8(0xD42F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C40;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C31;
                if g.should_yield() { return; }
                continue;
            }
            0x4C31 => {
                g.tick(12); g.a = g.read8(0xD471);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C40;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C38;
                if g.should_yield() { return; }
                continue;
            }
            0x4C38 => {
                g.tick(12); g.a = g.read8(0xD6FF);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C40;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C3E;
                if g.should_yield() { return; }
                continue;
            }
            0x4C3E => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C40 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C42 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.a = g.read8(0xD529);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C58;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C4A;
                if g.should_yield() { return; }
                continue;
            }
            0x4C4A => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C5B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C4E;
                if g.should_yield() { return; }
                continue;
            }
            0x4C4E => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C5E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C52;
                if g.should_yield() { return; }
                continue;
            }
            0x4C52 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C61;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C56;
                if g.should_yield() { return; }
                continue;
            }
            0x4C56 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C58 => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C5B => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C5E => {
                g.tick(8); g.a = 0x03;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C61 => {
                g.tick(8); g.a = 0x04;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C64 => {
                g.tick(12); g.set_hl(0xD42F);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C6E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C6B;
                if g.should_yield() { return; }
                continue;
            }
            0x4C6B => {
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C6E => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.a = g.read8(0xD529);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C86;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C78;
                if g.should_yield() { return; }
                continue;
            }
            0x4C78 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C89;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C7C;
                if g.should_yield() { return; }
                continue;
            }
            0x4C7C => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C8C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C80;
                if g.should_yield() { return; }
                continue;
            }
            0x4C80 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C8F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C84;
                if g.should_yield() { return; }
                continue;
            }
            0x4C84 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C86 => {
                g.tick(8); g.a = 0x06;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C89 => {
                g.tick(8); g.a = 0x05;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C8C => {
                g.tick(8); g.a = 0x07;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C8F => {
                g.tick(8); g.a = 0x08;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C92 => {
                g.tick(12); g.set_hl(0xD436);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CB0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C9A;
                if g.should_yield() { return; }
                continue;
            }
            0x4C9A => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CB0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C9D;
                if g.should_yield() { return; }
                continue;
            }
            0x4C9D => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0xD437);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(8); g.a = 0xFF;
                g.pc = 0x4CA8;
                if g.should_yield() { return; }
            }
            0x4CA8 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CA8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CAE;
                if g.should_yield() { return; }
                continue;
            }
            0x4CAE => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4CB0 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4CB2 => {
                g.tick(16); g.push16(0x4CB5); g.pc = 0x4D01; return;
            }
            0x4CB5 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CBF;
                    return;
                }
                g.tick(8);
                g.pc = 0x4CB8;
                if g.should_yield() { return; }
                continue;
            }
            0x4CB8 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(12);
                g.pc = 0x4CEA;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_4cbf(g: &mut Gb) {
    loop {
        match g.pc {
            0x4CBF => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xC2F4);
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CD9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CD1;
                if g.should_yield() { return; }
                continue;
            }
            0x4CD1 => {
                g.tick(8); g.a = 0x00;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4CEA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CD5;
                if g.should_yield() { return; }
                continue;
            }
            0x4CD5 => {
                g.tick(8); g.a = 0x04;
                g.tick(12);
                g.pc = 0x4CEA;
                if g.should_yield() { return; }
                continue;
            }
            0x4CD9 => {
                g.tick(12); g.a = g.read8(0xC2F5);
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CE7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CDF;
                if g.should_yield() { return; }
                continue;
            }
            0x4CDF => {
                g.tick(8); g.a = 0x0C;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4CEA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CE3;
                if g.should_yield() { return; }
                continue;
            }
            0x4CE3 => {
                g.tick(8); g.a = 0x08;
                g.tick(12);
                g.pc = 0x4CEA;
                if g.should_yield() { return; }
                continue;
            }
            0x4CE7 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.pc = 0x4CEA;
                if g.should_yield() { return; }
            }
            0x4CEA => {
                g.tick(12); g.write8(0xC1F9, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4CEE => {
                g.tick(12); g.set_hl(0xD436);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CFF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CF6;
                if g.should_yield() { return; }
                continue;
            }
            0x4CF6 => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0xD437);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.pc = 0x4CFE;
                if g.should_yield() { return; }
            }
            0x4CFA => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                if !g.flag_c() {
                    g.tick(16); g.push16(0x4CFE); g.pc = 0x7E19; return;
                }
                g.tick(12);
                g.pc = 0x4CFE;
                if g.should_yield() { return; }
                continue;
            }
            0x4CFE => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4CFF => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D01 => {
                g.tick(12); g.set_hl(0xD436);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4D15;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D09;
                if g.should_yield() { return; }
                continue;
            }
            0x4D09 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4D15;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D0C;
                if g.should_yield() { return; }
                continue;
            }
            0x4D0C => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0xD437);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D15 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D17 => {
                g.tick(12); g.a = g.read8(0xD436);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4D1D;
                if g.should_yield() { return; }
                continue;
            }
            0x4D1D => {
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4D23;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D21;
                if g.should_yield() { return; }
                continue;
            }
            0x4D21 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D23 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D25 => {
                g.tick(8); g.h = 0xC2;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4D3A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D33;
                if g.should_yield() { return; }
                continue;
            }
            0x4D33 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4D63;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D35;
                if g.should_yield() { return; }
                continue;
            }
            0x4D35 => {
                g.tick(8); g.alu_add(0x08);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4D63;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D3A;
                if g.should_yield() { return; }
                continue;
            }
            0x4D3A => {
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4D49;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D42;
                if g.should_yield() { return; }
                continue;
            }
            0x4D42 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4D63;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D44;
                if g.should_yield() { return; }
                continue;
            }
            0x4D44 => {
                g.tick(8); g.alu_add(0x09);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4D63;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D49;
                if g.should_yield() { return; }
                continue;
            }
            0x4D49 => {
                g.tick(16); g.push16(0x4D4C); g.pc = 0x4D83; return;
            }
            0x4D4C => {
                g.tick(8); g.d = 0x60;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4D63;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D53;
                if g.should_yield() { return; }
                continue;
            }
            0x4D53 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4D63;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D57;
                if g.should_yield() { return; }
                continue;
            }
            0x4D57 => {
                g.tick(12); g.set_bc(0xFFEC);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4D63;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D5F;
                if g.should_yield() { return; }
                continue;
            }
            0x4D5F => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4D6F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D63;
                if g.should_yield() { return; }
                continue;
            }
            0x4D63 => {
                g.tick(8); g.h = 0xC1;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x02);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(12);
                g.pc = 0x4D82;
                return;
            }
            0x4D6F => {
                g.tick(8); g.h = 0xC2;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x07);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD534);
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                g.tick(8); g.a = 0x00;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4D80;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D7E;
                if g.should_yield() { return; }
                continue;
            }
            0x4D7E => {
                g.tick(8); g.a = 0x80;
                g.pc = 0x4D80;
                if g.should_yield() { return; }
            }
            0x4D80 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.pc = 0x4D82;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_4d82(g: &mut Gb) {
    loop {
        match g.pc {
            0x4D82 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D83 => {
                g.tick(8); g.h = 0xC1;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_add(0x04);
                g.tick(8); g.alu_and(0xF0);
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_add(0x02);
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8); g.alu_add(0x14);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4DAD => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD46F);
                g.tick(8); g.alu_cp(0x50);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4DB8 => {
                g.tick(12); g.set_hl(0xD163);
                g.tick(12); g.set_de(0xD176);
                g.tick(12); g.set_bc(0xD272);
                g.tick(8); g.push16(g.hl());
                g.pc = 0x4DC2;
                if g.should_yield() { return; }
            }
            0x4DC2 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E0A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DC8;
                if g.should_yield() { return; }
                continue;
            }
            0x4DC8 => {
                g.tick(8); g.alu_cp(0x55);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DCC;
                if g.should_yield() { return; }
                continue;
            }
            0x4DCC => {
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD358);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DD4;
                if g.should_yield() { return; }
                continue;
            }
            0x4DD4 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD359);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DDB;
                if g.should_yield() { return; }
                continue;
            }
            0x4DDB => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xD157);
                g.tick(8); g.d = 0x06;
                g.pc = 0x4DE2;
                if g.should_yield() { return; }
            }
            0x4DE2 => {
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DFB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DE5;
                if g.should_yield() { return; }
                continue;
            }
            0x4DE5 => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DE2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DEB;
                if g.should_yield() { return; }
                continue;
            }
            0x4DEB => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.pc = 0x4DED;
                if g.should_yield() { return; }
            }
            0x4DED => {
                g.tick(12); g.set_hl(0x002C);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_hl(0x000B);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(12);
                g.pc = 0x4DC2;
                if g.should_yield() { return; }
                continue;
            }
            0x4DFB => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(12); g.set_bc(0xFFF5);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E0A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E07;
                if g.should_yield() { return; }
                continue;
            }
            0x4E07 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E0A => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E0D => {
                g.tick(12); g.set_hl(0xDA95);
                g.tick(12); g.set_bc(0x0021);
                g.tick(12); g.set_de(0xDD29);
                g.tick(12);
                g.pc = 0x4E21;
                if g.should_yield() { return; }
                continue;
            }
            0x4E18 => {
                g.tick(12); g.set_hl(0xD16A);
                g.tick(12); g.set_bc(0x002C);
                g.tick(12); g.set_de(0xD272);
                g.pc = 0x4E21;
                if g.should_yield() { return; }
            }
            0x4E21 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x4E27); g.pc = 0x3A74; return;
            }
            0x4E27 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x54);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E56;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E2C;
                if g.should_yield() { return; }
                continue;
            }
            0x4E2C => {
                g.tick(12); g.set_bc(0x000C);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xD358);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E56;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E36;
                if g.should_yield() { return; }
                continue;
            }
            0x4E36 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD359);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E56;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E3D;
                if g.should_yield() { return; }
                continue;
            }
            0x4E3D => {
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x4E48); g.pc = 0x3A74; return;
            }
            0x4E48 => {
                g.tick(12); g.set_de(0xD157);
                g.tick(8); g.b = 0x06;
                g.pc = 0x4E4D;
                if g.should_yield() { return; }
            }
            0x4E4D => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E58;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E50;
                if g.should_yield() { return; }
                continue;
            }
            0x4E50 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E4D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E56;
                if g.should_yield() { return; }
                continue;
            }
            0x4E56 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E58 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E5A => {
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x4E5E); g.pc = 0x4DB8; return;
            }
            0x4E5E => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4E60;
                if g.should_yield() { return; }
                continue;
            }
            0x4E60 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_cp(0x80);
                g.tick(12); g.a = g.read8(0xD470);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4E6C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E68;
                if g.should_yield() { return; }
                continue;
            }
            0x4E68 => {
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4E6E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E6B;
                if g.should_yield() { return; }
                continue;
            }
            0x4E6B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E6C => {
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4E6E;
                if g.should_yield() { return; }
                continue;
            }
            0x4E6E => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xD470, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E73 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0xD162);
                g.pc = 0x4E7A;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_4e7a(g: &mut Gb) {
    loop {
        match g.pc {
            0x4E7A => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EA9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E80;
                if g.should_yield() { return; }
                continue;
            }
            0x4E80 => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x4E84); g.pc = 0x4E18; return;
            }
            0x4E84 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4E9E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E87;
                if g.should_yield() { return; }
                continue;
            }
            0x4E87 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD16B);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x4E93); g.pc = 0x3A74; return;
            }
            0x4E93 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EA7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E9C;
                if g.should_yield() { return; }
                continue;
            }
            0x4E9C => {
                g.tick(12);
                g.pc = 0x4EA9;
                if g.should_yield() { return; }
                continue;
            }
            0x4E9E => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12);
                g.pc = 0x4E7A;
                if g.should_yield() { return; }
                continue;
            }
            0x4EA7 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4EA9 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F0C => {
                g.tick(12); g.a = g.read8(0xD435);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4F11;
                if g.should_yield() { return; }
                continue;
            }
            0x4F11 => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(8); g.alu_cp(0x0F);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4F16;
                if g.should_yield() { return; }
                continue;
            }
            0x4F16 => {
                g.tick(16); g.push16(0x4F19); g.pc = 0x4F20; return;
            }
            0x4F19 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(12); g.write8(0xD435, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F20 => {
                g.tick(8); g.a = 0xD4;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF0C, g.a);
                g.tick(16); g.push16(0x4F30); g.pc = 0x2817; return;
            }
            0x4F30 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF0C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F35 => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.pc = 0x4F3D;
                if g.should_yield() { return; }
            }
            0x4F3D => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F53;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F43;
                if g.should_yield() { return; }
                continue;
            }
            0x4F43 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x4F54);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(16); g.push16(0x4F51); g.pc = 0x3E98; return;
            }
            0x4F51 => {
                g.tick(12);
                g.pc = 0x4F3D;
                if g.should_yield() { return; }
                continue;
            }
            0x4F53 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F6A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F6B => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x4F75); g.pc = 0x3C36; return;
            }
            0x4F75 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F77 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4);
                g.tick(16); g.push16(0x4F7F); g.pc = 0x4F81; return;
            }
            0x4F7F => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F81 => {
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4F84;
                if g.should_yield() { return; }
                continue;
            }
            0x4F84 => {
                g.tick(12); g.set_hl(0x4000);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x4F8C); g.pc = 0x3E84; return;
            }
            0x4F8C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F8D => {
                g.tick(12); g.a = g.read8(0xCFCA);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x4F9C); g.pc = 0x4FA2; return;
            }
            0x4F9C => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4FA2 => {
                g.tick(12); g.write8(0xCD50, g.a);
                g.tick(8); g.a = 0x0F;
                g.tick(12); g.write8(0xCD4F, g.a);
                g.tick(8); g.a = 0x4C;
                g.tick(16); g.push16(0x4FAF); g.pc = 0x3EB4; return;
            }
            0x4FAF => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4FB0 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.push16(g.de());
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x4FBC); g.pc = 0x52A1; return;
            }
            0x4FBC => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4FBE => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16); g.push16(0x4FC5); g.pc = 0x372F; return;
            }
            0x4FC5 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_4fc7(g: &mut Gb) {
    loop {
        match g.pc {
            0x4FC7 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x4FDA);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(16); g.push16(0x4FD8); g.pc = 0x3E98; return;
            }
            0x4FD8 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4FE8 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4FE9 => {
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x4FED); g.pc = 0x4FF2; return;
            }
            0x4FED => {
                g.tick(16); g.push16(0x4FF0); g.pc = 0x231C; return;
            }
            0x4FF0 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4FF2 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_xor(0x04);
                g.tick(12); g.write8(0xC1F9, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4FFB => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5001 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12);
                g.pc = 0x500F;
                if g.should_yield() { return; }
                continue;
            }
            0x5004 => {
                g.tick(16); g.push16(0x5007); g.pc = 0x505E; return;
            }
            0x5007 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x500F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5009;
                if g.should_yield() { return; }
                continue;
            }
            0x5009 => {
                g.tick(16); g.push16(0x500C); g.pc = 0x5978; return;
            }
            0x500C => {
                g.tick(16); g.push16(0x500F); g.pc = 0x4FFB; return;
            }
            0x500F => {
                g.tick(12); g.write8(0xD447, g.a);
                g.tick(12); g.set_hl(0x5019);
                g.tick(16); g.push16(0x5018); g.pc = 0x4F35; return;
            }
            0x5018 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x505E => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x5A);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5077;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5065;
                if g.should_yield() { return; }
                continue;
            }
            0x5065 => {
                g.tick(12); g.set_hl(0xD492);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                g.tick(8); g.a = 0x1D;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50C9;
                    return;
                }
                g.tick(8);
                g.pc = 0x506E;
                if g.should_yield() { return; }
                continue;
            }
            0x506E => {
                g.tick(16); g.push16(0x5071); g.pc = 0x154A; return;
            }
            0x5071 => {
                g.tick(8); g.a = 0x1E;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50C9;
                    return;
                }
                g.tick(8);
                g.pc = 0x5075;
                if g.should_yield() { return; }
                continue;
            }
            0x5075 => {
                g.tick(12);
                g.pc = 0x5096;
                if g.should_yield() { return; }
                continue;
            }
            0x5077 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x3A);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5087;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x507E;
                if g.should_yield() { return; }
                continue;
            }
            0x507E => {
                g.tick(16); g.push16(0x5081); g.pc = 0x154A; return;
            }
            0x5081 => {
                g.tick(8); g.a = 0x1A;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50C9;
                    return;
                }
                g.tick(8);
                g.pc = 0x5085;
                if g.should_yield() { return; }
                continue;
            }
            0x5085 => {
                g.tick(12);
                g.pc = 0x5096;
                if g.should_yield() { return; }
                continue;
            }
            0x5087 => {
                g.tick(12); g.set_hl(0x64AE);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x508F); g.pc = 0x3E84; return;
            }
            0x508F => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50C9;
                    return;
                }
                g.tick(8);
                g.pc = 0x5094;
                if g.should_yield() { return; }
                continue;
            }
            0x5094 => {
                g.tick(12);
                g.pc = 0x5096;
                if g.should_yield() { return; }
                continue;
            }
            0x5096 => {
                g.tick(16); g.push16(0x5099); g.pc = 0x50D0; return;
            }
            0x5099 => {
                g.tick(8); g.a = 0x0B;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x50C9;
                    return;
                }
                g.tick(8);
                g.pc = 0x509D;
                if g.should_yield() { return; }
                continue;
            }
            0x509D => {
                g.tick(12); g.set_hl(0x4E73);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x50A5); g.pc = 0x3E84; return;
            }
            0x50A5 => {
                g.tick(8); g.a = 0x1C;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x50C9;
                    return;
                }
                g.tick(8);
                g.pc = 0x50A9;
                if g.should_yield() { return; }
                continue;
            }
            0x50A9 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x8E);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x50B6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50B0;
                if g.should_yield() { return; }
                continue;
            }
            0x50B0 => {
                g.tick(8); g.alu_cp(0x95);
                g.tick(8); g.a = 0x16;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x50C9;
                    return;
                }
                g.tick(8);
                g.pc = 0x50B6;
                if g.should_yield() { return; }
                continue;
            }
            0x50B6 => {
                g.tick(12); g.a = g.read8(0xD49B);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50C7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50BC;
                if g.should_yield() { return; }
                continue;
            }
            0x50BC => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x50CB);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12);
                g.pc = 0x50C9;
                return;
            }
            0x50C7 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_50c9(g: &mut Gb) {
    loop {
        match g.pc {
            0x50C9 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x50D0 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF91, g.a);
                g.pc = 0x50D4;
                if g.should_yield() { return; }
            }
            0x50D4 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xD163);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5113;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50E3;
                if g.should_yield() { return; }
                continue;
            }
            0x50E3 => {
                g.tick(8); g.alu_cp(0x54);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5104;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50E7;
                if g.should_yield() { return; }
                continue;
            }
            0x50E7 => {
                g.tick(12); g.set_hl(0x4E18);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x50EF); g.pc = 0x3E84; return;
            }
            0x50EF => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5104;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50F1;
                if g.should_yield() { return; }
                continue;
            }
            0x50F1 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD16E);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x50FD); g.pc = 0x3A74; return;
            }
            0x50FD => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x07);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5113;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5102;
                if g.should_yield() { return; }
                continue;
            }
            0x5102 => {
                g.tick(12);
                g.pc = 0x5111;
                if g.should_yield() { return; }
                continue;
            }
            0x5104 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(8); g.alu_cp(0x05);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5113;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x510B;
                if g.should_yield() { return; }
                continue;
            }
            0x510B => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12);
                g.pc = 0x50D4;
                if g.should_yield() { return; }
                continue;
            }
            0x5111 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5113 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5252 => {
                g.tick(8); g.a = 0x40;
                g.tick(8); g.write8(0xFFFC, g.a);
                g.tick(16); g.push16(0x5259); g.pc = 0x58AB; return;
            }
            0x5259 => {
                g.tick(16); g.push16(0x525C); g.pc = 0x5266; return;
            }
            0x525C => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5262;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x525F;
                if g.should_yield() { return; }
                continue;
            }
            0x525F => {
                g.tick(16); g.push16(0x5262); g.pc = 0x159B; return;
            }
            0x5262 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFFC, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5266 => {
                g.tick(12); g.a = g.read8(0xC2F4);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xC2F5);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5280;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5276;
                if g.should_yield() { return; }
                continue;
            }
            0x5276 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x527E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5278;
                if g.should_yield() { return; }
                continue;
            }
            0x5278 => {
                g.tick(12); g.set_hl(0x5294);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x527E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5280 => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x528E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5288;
                if g.should_yield() { return; }
                continue;
            }
            0x5288 => {
                g.tick(12); g.set_hl(0x5299);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x528E => {
                g.tick(12); g.set_hl(0x529D);
                g.tick(8); g.a = 0x03;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x52A1 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xD449, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD44A, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD44B, g.a);
                g.tick(16); g.push16(0x52B0); g.pc = 0x52C1; return;
            }
            0x52B0 => {
                g.tick(16); g.push16(0x52B3); g.pc = 0x52F5; return;
            }
            0x52B3 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x52BA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52B5;
                if g.should_yield() { return; }
                continue;
            }
            0x52B5 => {
                g.tick(16); g.push16(0x52B8); g.pc = 0x5329; return;
            }
            0x52B8 => {
                g.tick(12);
                g.pc = 0x52B0;
                if g.should_yield() { return; }
                continue;
            }
            0x52BA => {
                g.tick(16); g.push16(0x52BD); g.pc = 0x52C1; return;
            }
            0x52BD => {
                g.tick(16); g.push16(0x52C0); g.pc = 0x1E64; return;
            }
            0x52C0 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x52C1 => {
                g.tick(12); g.a = g.read8(0xCFCA);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xC100);
                g.tick(12); g.set_de(0xC1F0);
                g.tick(8); g.c = 0x10;
                g.tick(16); g.push16(0x52D8); g.pc = 0x52EB; return;
            }
            0x52D8 => {
                g.tick(12); g.set_hl(0xC200);
                g.tick(12); g.set_de(0xC2F0);
                g.tick(8); g.c = 0x10;
                g.tick(16); g.push16(0x52E3); g.pc = 0x52EB; return;
            }
            0x52E3 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_52eb(g: &mut Gb) {
    loop {
        match g.pc {
            0x52EB => {
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52EB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52F4;
                if g.should_yield() { return; }
                continue;
            }
            0x52F4 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x52F5 => {
                g.tick(16); g.push16(0x52F8); g.pc = 0x157C; return;
            }
            0x52F8 => {
                g.tick(8); g.alu_cp(0x3F);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x52FB;
                if g.should_yield() { return; }
                continue;
            }
            0x52FB => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x53B0);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD44E, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x80);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5311;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x530E;
                if g.should_yield() { return; }
                continue;
            }
            0x530E => {
                g.tick(16); g.push16(0x5311); g.pc = 0x157C; return;
            }
            0x5311 => {
                g.tick(12); g.write8(0xD44D, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD450, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x80);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5320;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x531D;
                if g.should_yield() { return; }
                continue;
            }
            0x531D => {
                g.tick(16); g.push16(0x5320); g.pc = 0x157C; return;
            }
            0x5320 => {
                g.tick(12); g.write8(0xD44F, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD451, g.a);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5329 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD44C, g.a);
                g.tick(12); g.write8(0xD457, g.a);
                g.tick(12); g.write8(0xD458, g.a);
                g.tick(12); g.a = g.read8(0xC207);
                g.tick(8); g.push16(g.af());
                g.pc = 0x5337;
                if g.should_yield() { return; }
            }
            0x5337 => {
                g.tick(12); g.set_bc(0xC100);
                g.tick(12); g.a = g.read8(0xD44E);
                g.tick(12); g.set_hl(0x54AC);
                g.tick(16); g.push16(0x5343); g.pc = 0x5365; return;
            }
            0x5343 => {
                g.tick(12); g.a = g.read8(0xD450);
                g.tick(12); g.set_hl(0x565C);
                g.tick(16); g.push16(0x534C); g.pc = 0x5365; return;
            }
            0x534C => {
                g.tick(16); g.push16(0x534F); g.pc = 0x536E; return;
            }
            0x534F => {
                g.tick(16); g.push16(0x5352); g.pc = 0x539D; return;
            }
            0x5352 => {
                g.tick(16); g.push16(0x5355); g.pc = 0x1E64; return;
            }
            0x5355 => {
                g.tick(16); g.push16(0x5358); g.pc = 0x1E64; return;
            }
            0x5358 => {
                g.tick(12); g.set_hl(0xD44C);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5337;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x535F;
                if g.should_yield() { return; }
                continue;
            }
            0x535F => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xC207, g.a);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5365 => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); g.pc = g.hl(); return;
            }
            0x536E => {
                g.tick(12); g.set_hl(0x0002);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xD452);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD454);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xD456);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(12); g.set_hl(0x0004);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD453);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xD455);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(12); g.set_hl(0x0006);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD44C);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5396;
                if g.should_yield() { return; }
                continue;
            }
            0x5396 => {
                g.tick(12); g.set_hl(0x0107);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x539D => {
                g.tick(12); g.set_hl(0xD44C);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD735);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x53AA;
                if g.should_yield() { return; }
                continue;
            }
            0x53AA => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x53AF); g.pc = 0x57F3; return;
            }
            0x53AF => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x54DC => {
                g.tick(12); g.a = g.read8(0xD44C);
                g.tick(8);
                g.a = g.a | 0x80;
                g.tick(12); g.write8(0xD44C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x54E5 => {
                g.tick(16); g.push16(0x54E8); g.pc = 0x54DC; return;
            }
            0x54E8 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x54E9 => {
                g.tick(12); g.set_hl(0x0004);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD454, g.a);
                g.tick(12); g.set_hl(0x0006);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD453, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD456, g.a);
                g.tick(12); g.write8(0xD455, g.a);
                g.tick(16); g.push16(0x5503); g.pc = 0x54DC; return;
            }
            0x5503 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5504 => {
                g.tick(16); g.push16(0x5507); g.pc = 0x5775; return;
            }
            0x5507 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5508;
                if g.should_yield() { return; }
                continue;
            }
            0x5508 => {
                g.tick(16); g.push16(0x550B); g.pc = 0x54DC; return;
            }
            0x550B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x550C => {
                g.tick(16); g.push16(0x550F); g.pc = 0x575F; return;
            }
            0x550F => {
                g.tick(12);
                g.pc = 0x558C;
                return;
            }
            0x5511 => {
                g.tick(16); g.push16(0x5514); g.pc = 0x575F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

