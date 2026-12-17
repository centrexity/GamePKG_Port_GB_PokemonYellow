// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x0A (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_0a_7a52(g: &mut Gb) {
    loop {
        match g.pc {
            0x7A52 => {
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); g.a = g.read8(0xFF00 | (g.c as u16));
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_xor(v_t);
                g.tick(8); g.h = 0x00;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.l; g.alu_cp(v_t);
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_t = g.e; g.d = v_t;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(4); let v_t = g.d; g.alu_xor(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_xor(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x78);
                g.pc = 0x7A6B;
                return;
            }
            0x7D4C => {
                g.tick(16); g.push16(0x7D4F); g.pc = 0x3ED7; return;
            }
            0x7D4F => {
                g.tick(8); g.a = g.read8(0xFF47);
                g.tick(8); g.alu_xor(0xFF);
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x7D58); g.pc = 0x3021; return;
            }
            0x7D58 => {
                g.tick(8); g.c = 0x04;
                g.tick(16); g.push16(0x7D5D); g.pc = 0x372F; return;
            }
            0x7D5D => {
                g.tick(8); g.a = g.read8(0xFF47);
                g.tick(8); g.alu_xor(0xFF);
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x7D66); g.pc = 0x3021; return;
            }
            0x7D66 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7D67 => {
                g.tick(16); g.push16(0x7D6A); g.pc = 0x3ED7; return;
            }
            0x7D6A => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD09F, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x7D70;
                if g.should_yield() { return; }
            }
            0x7D70 => {
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(16); g.push16(0x7D75); g.pc = 0x7D81; return;
            }
            0x7D75 => {
                g.tick(16); g.push16(0x7D78); g.pc = 0x7D81; return;
            }
            0x7D78 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.a = v_t;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7D70;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7D7C;
                if g.should_yield() { return; }
                continue;
            }
            0x7D7C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD09F, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7D81 => {
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(4); let v_t = g.b; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.write8(0xFF4A, g.a);
                g.tick(8); g.c = 0x03;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x7D8D => {
                g.tick(16); g.push16(0x7D90); g.pc = 0x3ED7; return;
            }
            0x7D90 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x7D91;
                if g.should_yield() { return; }
            }
            0x7D91 => {
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(16); g.push16(0x7D96); g.pc = 0x7DA7; return;
            }
            0x7D96 => {
                g.tick(8); g.c = 0x01;
                g.tick(16); g.push16(0x7D9B); g.pc = 0x372F; return;
            }
            0x7D9B => {
                g.tick(16); g.push16(0x7D9E); g.pc = 0x7DA7; return;
            }
            0x7D9E => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.a = v_t;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7D91;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7DA2;
                if g.should_yield() { return; }
                continue;
            }
            0x7DA2 => {
                g.tick(8); g.a = 0x07;
                g.tick(8); g.write8(0xFF4B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7DA7 => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.b; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DB1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7DB0;
                if g.should_yield() { return; }
                continue;
            }
            0x7DB0 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x7DB1;
                if g.should_yield() { return; }
            }
            0x7DB1 => {
                g.tick(8); g.alu_add(0x07);
                g.tick(8); g.write8(0xFF4B, g.a);
                g.tick(8); g.c = 0x04;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x7DBA => {
                g.tick(12); g.set_hl(0x66F1);
                g.tick(8); g.b = 0x0F;
                g.tick(16); g.push16(0x7DC2); g.pc = 0x3E84; return;
            }
            0x7DC2 => {
                g.tick(12); g.a = g.read8(0xD05E);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DF8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7DC8;
                if g.should_yield() { return; }
                continue;
            }
            0x7DC8 => {
                g.tick(12); g.set_hl(0xD067);
                g.tick(12); g.set_de(0xCFE9);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DD9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7DD3;
                if g.should_yield() { return; }
                continue;
            }
            0x7DD3 => {
                g.tick(12); g.set_hl(0xD062);
                g.tick(12); g.set_de(0xD018);
                g.pc = 0x7DD9;
                if g.should_yield() { return; }
            }
            0x7DD9 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x16);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DF8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7DDE;
                if g.should_yield() { return; }
                continue;
            }
            0x7DDE => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x16);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DF8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7DE4;
                if g.should_yield() { return; }
                continue;
            }
            0x7DE4 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DF8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7DE8;
                if g.should_yield() { return; }
                continue;
            }
            0x7DE8 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x7B83);
                g.tick(8); g.b = 0x0F;
                g.tick(16); g.push16(0x7DF2); g.pc = 0x3E84; return;
            }
            0x7DF2 => {
                g.tick(12); g.set_hl(0x7E03);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x7DF8 => {
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x7DFD); g.pc = 0x372F; return;
            }
            0x7DFD => {
                g.tick(12); g.set_hl(0x7E08);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

