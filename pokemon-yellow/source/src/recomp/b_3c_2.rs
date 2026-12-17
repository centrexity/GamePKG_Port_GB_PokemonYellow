// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x3C (part 2).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_3c_667f(g: &mut Gb) {
    loop {
        match g.pc {
            0x667F => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6688;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6685;
                if g.should_yield() { return; }
                continue;
            }
            0x6685 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12);
                g.pc = 0x668A;
                if g.should_yield() { return; }
                continue;
            }
            0x6688 => {
                g.tick(8); g.a = 0xFF;
                g.pc = 0x668A;
                if g.should_yield() { return; }
            }
            0x668A => {
                g.tick(8); g.write8(0xFFEA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x66A6 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0xA067;
                    return;
                }
                g.tick(12);
                g.pc = 0x66AC;
                if g.should_yield() { return; }
                continue;
            }
            0x66AC => {
                g.tick(8); g.ime = true; g.ime_delay = 0; g.pc = g.pop16(); return;
            }
            0x6714 => {
                g.tick(8); g.h = 0x6A;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.c; g.l = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x66A6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x671C;
                if g.should_yield() { return; }
                continue;
            }
            0x671C => {
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(12); g.set_bc(0x69A3);
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(4); let v_t = g.d; g.alu_xor(v_t);
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.alu_or(v_t);
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                if !g.flag_z() {
                    g.tick(16); g.push16(0x672A); g.pc = 0x3469; return;
                }
                g.tick(12);
                g.pc = 0x672A;
                if g.should_yield() { return; }
                continue;
            }
            0x672A => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(8); g.write8(g.hl(), 0xDE);
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.pc = 0x6730;
                return;
            }
            0x6774 => {
                g.tick(4); let v_t = g.l; g.alu_and(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.h; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_and(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.l = v_t;
                g.tick(4); let v_t = g.d; g.alu_xor(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(4); let v_t = g.h; g.l = v_t;
                g.tick(4); let v_t = g.e; g.alu_xor(v_t);
                g.tick(16);
                g.pc = 0xFF6C;
                return;
            }
            0x6781 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x6774;
                if g.should_yield() { return; }
                continue;
            }
            0x6788 => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x678F); g.pc = 0x0038; return;
            }
            0x678F => {
                g.tick(4); g.op_rrca();
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(12); g.set_de(0x741D);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x6796); g.pc = 0x0038; return;
            }
            0x6796 => {
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(8); g.push16(0x679D); g.pc = 0x0038; return;
            }
            0x679D => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_bc(0x1D36);
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.e; g.alu_and(v_t);
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(8); g.push16(0x67AA); g.pc = 0x0038; return;
            }
            0x67AA => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_bc(0x1D28);
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x67BD); g.pc = 0x0038; return;
            }
            0x67BD => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(8); g.b = 0x35;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x67C4); g.pc = 0x0038; return;
            }
            0x67C4 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); g.do_stop(); g.pc = 0x67C7; return;
            }
            0x67C7 => {
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x67CB); g.pc = 0x0038; return;
            }
            0x67CB => {
                g.tick(8); g.c = 0x08;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x67D2); g.pc = 0x0038; return;
            }
            0x67D2 => {
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(8); g.c = 0x53;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x67D9); g.pc = 0x0038; return;
            }
            0x67D9 => {
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rrca();
                g.tick(12); g.sp = 0x741D;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x67E0); g.pc = 0x0038; return;
            }
            0x67E0 => {
                g.tick(4); g.do_stop(); g.pc = 0x67E2; return;
            }
            0x67E2 => {
                g.tick(4); let v_t = g.e; g.d = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x67E7); g.pc = 0x0038; return;
            }
            0x67E7 => {
                g.tick(12); g.set_de(0x0219);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x67EE); g.pc = 0x0038; return;
            }
            0x67EE => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.set_bc(0x1D14);
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.do_stop(); g.pc = 0x67F7; return;
            }
            0x67F7 => {
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x67FB); g.pc = 0x0038; return;
            }
            0x67FB => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_hl(0x1D50);
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x6808); g.pc = 0x0038; return;
            }
            0x6808 => {
                g.tick(12); g.set_bc(0x1203);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x680F); g.pc = 0x0038; return;
            }
            0x680F => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4);
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.e; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4);
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.e; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x6822); g.pc = 0x0038; return;
            }
            0x6822 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.do_stop(); g.pc = 0x6826; return;
            }
            0x6826 => {
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x682F); g.pc = 0x0038; return;
            }
            0x682F => {
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(12); g.sp = 0x741D;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x683C); g.pc = 0x0038; return;
            }
            0x683C => {
                g.tick(4); g.op_rrca();
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x6843); g.pc = 0x0038; return;
            }
            0x6843 => {
                g.tick(12); g.set_de(0x311B);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x684A); g.pc = 0x0038; return;
            }
            0x684A => {
                g.tick(12); g.set_bc(0x1319);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x6851); g.pc = 0x0038; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3c_6851(g: &mut Gb) {
    loop {
        match g.pc {
            0x6851 => {
                g.tick(12); g.set_de(0x1309);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.pc = 0x6857;
                if g.should_yield() { return; }
            }
            0x6857 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); g.do_stop(); g.pc = 0x685A; return;
            }
            0x685A => {
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x685E); g.pc = 0x0038; return;
            }
            0x685E => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(12); g.write8(0x2C18, (g.sp & 0xFF) as u8); g.write8(0x2C19, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x6857;
                if g.should_yield() { return; }
                continue;
            }
            0x6878 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6898;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x687B;
                if g.should_yield() { return; }
                continue;
            }
            0x687B => {
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x687F); g.pc = 0x0038; return;
            }
            0x687F => {
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x6886); g.pc = 0x0038; return;
            }
            0x6886 => {
                g.tick(8); g.c = 0x01;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); g.do_stop(); g.pc = 0x688F; return;
            }
            0x688F => {
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x6893); g.pc = 0x0038; return;
            }
            0x6893 => {
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(12); g.set_bc(0x1704);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x689A); g.pc = 0xFF5B; return;
                }
                g.tick(12);
                g.pc = 0x689A;
                if g.should_yield() { return; }
                continue;
            }
            0x6898 => {
                g.tick(4);
                g.tick(8); g.push16(0x689A); g.pc = 0x0038; return;
            }
            0x689A => {
                g.tick(8); g.c = 0x0F;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x68BB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x689E;
                if g.should_yield() { return; }
                continue;
            }
            0x689E => {
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(12); g.write8(0x1D10, (g.sp & 0xFF) as u8); g.write8(0x1D11, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(12); g.set_de(0x1D4F);
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.write8(g.hl(), 0x1D);
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0x1D53, (g.sp & 0xFF) as u8); g.write8(0x1D54, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x68B9); g.pc = 0x0038; return;
            }
            0x68B9 => {
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(8); g.alu_add_hl(g.bc());
                g.pc = 0x68BB;
                if g.should_yield() { return; }
            }
            0x68BB => {
                g.tick(4); g.do_stop(); g.pc = 0x68BD; return;
            }
            0x68BD => {
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(12); g.write8(0x1D51, (g.sp & 0xFF) as u8); g.write8(0x1D52, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x68CC); g.pc = 0x0038; return;
            }
            0x68CC => {
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); g.do_stop(); g.pc = 0x68D6; return;
            }
            0x68D6 => {
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x68D9); g.pc = 0x0038; return;
            }
            0x68D9 => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.h = 0x50;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_bc(0x520A);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x68E6); g.pc = 0x0038; return;
            }
            0x68E6 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12); g.set_bc(0x0704);
                g.tick(4);
                g.tick(4); let v_t = g.l; g.h = v_t;
                g.tick(8); g.push16(0x68ED); g.pc = 0x0038; return;
            }
            0x68ED => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x68F3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x68F0;
                if g.should_yield() { return; }
                continue;
            }
            0x68F0 => {
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.pc = 0x68F3;
                if g.should_yield() { return; }
            }
            0x68F3 => {
                g.tick(8); g.push16(0x68F4); g.pc = 0x0038; return;
            }
            0x68F4 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(12); g.write8(0x2C18, (g.sp & 0xFF) as u8); g.write8(0x2C19, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x68ED;
                if g.should_yield() { return; }
                continue;
            }
            0x6901 => {
                g.tick(4); g.op_rlca();
                g.tick(8); g.c = 0x50;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x6908); g.pc = 0x0038; return;
            }
            0x6908 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x690B;
                if g.should_yield() { return; }
                continue;
            }
            0x690B => {
                g.tick(12); g.write8(0x5887, (g.sp & 0xFF) as u8); g.write8(0x5888, (g.sp >> 8) as u8);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6911;
                if g.should_yield() { return; }
                continue;
            }
            0x6911 => {
                g.tick(12); g.write8(0x5867, (g.sp & 0xFF) as u8); g.write8(0x5868, (g.sp >> 8) as u8);
                g.tick(8); g.push16(0x6915); g.pc = 0x0038; return;
            }
            0x6915 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6918;
                if g.should_yield() { return; }
                continue;
            }
            0x6918 => {
                g.tick(12); g.write8(0x5887, (g.sp & 0xFF) as u8); g.write8(0x5888, (g.sp >> 8) as u8);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x691E;
                if g.should_yield() { return; }
                continue;
            }
            0x691E => {
                g.tick(12); g.write8(0x5867, (g.sp & 0xFF) as u8); g.write8(0x5868, (g.sp >> 8) as u8);
                g.tick(8); g.push16(0x6922); g.pc = 0x0038; return;
            }
            0x6922 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(12); g.write8(0x14FF, (g.sp & 0xFF) as u8); g.write8(0x1500, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(8); g.push16(0x692F); g.pc = 0x0038; return;
            }
            0x692F => {
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rrca();
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x6922;
                if g.should_yield() { return; }
                continue;
            }
            0x6936 => {
                g.tick(12); g.set_bc(0x3101);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x693D); g.pc = 0x0038; return;
            }
            0x693D => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.pc = 0x6943;
                if g.should_yield() { return; }
            }
            0x6943 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.b = 0x04;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.b; g.l = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.l; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(8); g.push16(0x6956); g.pc = 0x0038; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3c_6956(g: &mut Gb) {
    loop {
        match g.pc {
            0x6956 => {
                g.tick(4); g.op_rrca();
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x6943;
                return;
            }
            0x695D => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x698E;
                if g.should_yield() { return; }
                continue;
            }
            0x696A => {
                g.tick(12); g.set_bc(0x0400);
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6973;
                if g.should_yield() { return; }
                continue;
            }
            0x6973 => {
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_xor(v_t);
                g.tick(4);
                g.tick(8); g.push16(0x6977); g.pc = 0x0038; return;
            }
            0x6977 => {
                g.tick(12); g.set_bc(0x0400);
                g.tick(12);
                g.pc = 0x695D;
                if g.should_yield() { return; }
                continue;
            }
            0x698A => {
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); g.op_rlca();
                g.pc = 0x698E;
                if g.should_yield() { return; }
            }
            0x698E => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); g.op_rlca();
                g.tick(8); g.alu_cp(0x62);
                g.tick(12); g.set_bc(0x0400);
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(12); g.set_bc(0x0401);
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(8); g.push16(0x69A3); g.pc = 0x0038; return;
            }
            0x69A3 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.c = 0x14;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x69AA); g.pc = 0x0038; return;
            }
            0x69AA => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(12); g.write8(0x2C18, (g.sp & 0xFF) as u8); g.write8(0x2C19, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.pc = 0x69B1;
                if g.should_yield() { return; }
            }
            0x69B1 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x69A3;
                if g.should_yield() { return; }
                continue;
            }
            0x69B7 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.alu_or(0x68);
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); g.op_rla();
                g.tick(4);
                g.tick(4); let v_t = g.h; g.e = v_t;
                g.tick(8); g.push16(0x69C4); g.pc = 0x0038; return;
            }
            0x69C4 => {
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rrca();
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x69B1;
                if g.should_yield() { return; }
                continue;
            }
            0x69CB => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x69B7;
                if g.should_yield() { return; }
                continue;
            }
            0x69D1 => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); g.op_rla();
                g.tick(8); g.alu_and(0x5B);
                g.tick(8); g.b = 0x02;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); g.op_rla();
                g.pc = 0x69DB;
                return;
            }
            0x69DE => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x69CB;
                if g.should_yield() { return; }
                continue;
            }
            0x69E4 => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(8); g.b = 0x04;
                g.tick(12);
                g.pc = 0x69D1;
                if g.should_yield() { return; }
                continue;
            }
            0x69EB => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(12); g.write8(0x2C18, (g.sp & 0xFF) as u8); g.write8(0x2C19, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x69E4;
                if g.should_yield() { return; }
                continue;
            }
            0x69F8 => {
                g.tick(12); g.write8(0x280F, (g.sp & 0xFF) as u8); g.write8(0x2810, (g.sp >> 8) as u8);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.pc = 0x69FC;
                if g.should_yield() { return; }
            }
            0x69F9 => {
                g.tick(4); g.op_rrca();
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6A19;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x69FC;
                if g.should_yield() { return; }
                continue;
            }
            0x69FC => {
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x69FF); g.pc = 0x0038; return;
            }
            0x69FF => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(12); g.write8(0x2C18, (g.sp & 0xFF) as u8); g.write8(0x2C19, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x69F8;
                if g.should_yield() { return; }
                continue;
            }
            0x6A0C => {
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x69F9;
                if g.should_yield() { return; }
                continue;
            }
            0x6A19 => {
                g.tick(4);
                g.tick(12); g.set_bc(0x07D0);
                g.pc = 0x6A1D;
                return;
            }
            0x6A3E => {
                g.tick(4); g.op_rlca();
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x6A45); g.pc = 0x0038; return;
            }
            0x6A45 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(12); g.write8(0x2C18, (g.sp & 0xFF) as u8); g.write8(0x2C19, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x6A3E;
                if g.should_yield() { return; }
                continue;
            }
            0x6A52 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x6A59); g.pc = 0x0038; return;
            }
            0x6A59 => {
                g.tick(12); g.set_bc(0x0000);
                g.tick(4); g.op_rlca();
                g.tick(8); g.sp = g.sp.wrapping_sub(1);
                g.tick(4); let v_t = g.l; g.h = v_t;
                g.tick(12); g.set_bc(0x0001);
                g.tick(4); g.op_rlca();
                g.tick(8); g.sp = g.sp.wrapping_sub(1);
                g.tick(4); let v_t = g.l; g.h = v_t;
                g.tick(12); g.set_bc(0x0007);
                g.tick(4); g.op_rlca();
                g.tick(8); g.sp = g.sp.wrapping_sub(1);
                g.tick(4); let v_t = g.l; g.h = v_t;
                g.tick(8); g.push16(0x6A6C); g.pc = 0x0038; return;
            }
            0x6A66 => {
                g.tick(4); g.op_rlca();
                g.tick(4);
                g.tick(4); g.op_rlca();
                g.tick(8); g.sp = g.sp.wrapping_sub(1);
                g.tick(4); let v_t = g.l; g.h = v_t;
                g.tick(8); g.push16(0x6A6C); g.pc = 0x0038; return;
            }
            0x6A6C => {
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(8); g.c = 0x51;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x6A73); g.pc = 0x0038; return;
            }
            0x6A73 => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x6A66;
                if g.should_yield() { return; }
                continue;
            }
            0x6A7A => {
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x6AAA;
                if g.should_yield() { return; }
                continue;
            }
            0x6A80 => {
                g.tick(4);
                g.tick(12); g.set_bc(0x1704);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_t = g.h; g.e = v_t;
                g.tick(4);
                g.tick(8); g.b = 0x04;
                g.tick(4); g.op_rla();
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6AE8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6A8C;
                if g.should_yield() { return; }
                continue;
            }
            0x6A8C => {
                g.tick(8); g.push16(0x6A8D); g.pc = 0x0038; return;
            }
            0x6A8D => {
                g.tick(8); g.c = 0x03;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x6A7A;
                if g.should_yield() { return; }
                continue;
            }
            0x6AAA => {
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(12); g.set_bc(0x1702);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(4); g.op_rlca();
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(8); g.b = 0x17;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(12); g.write8(0x6017, (g.sp & 0xFF) as u8); g.write8(0x6018, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); g.op_rlca();
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); g.op_rlca();
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(4); g.op_rlca();
                g.pc = 0x6AE8;
                if g.should_yield() { return; }
            }
            0x6AE8 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.c = 0x17;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.push16(0x6AFA); g.pc = 0x0038; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3c_6afa(g: &mut Gb) {
    loop {
        match g.pc {
            0x6AFA => {
                g.tick(4); g.op_rrca();
                g.pc = 0x6AFB;
                if g.should_yield() { return; }
            }
            0x6AFB => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6B4C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6AFD;
                if g.should_yield() { return; }
                continue;
            }
            0x6AFD => {
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x6B01); g.pc = 0x0038; return;
            }
            0x6B01 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(12); g.write8(0x2C18, (g.sp & 0xFF) as u8); g.write8(0x2C19, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(8); g.push16(0x6B08); g.pc = 0x0038; return;
            }
            0x6B08 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x6AFB;
                if g.should_yield() { return; }
                continue;
            }
            0x6B0F => {
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x17);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.e = v_t;
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.write8(g.hl(), 0x17);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.e = v_t;
                g.pc = 0x6B1B;
                if g.should_yield() { return; }
            }
            0x6B1B => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.pc = 0x6B1C;
                if g.should_yield() { return; }
            }
            0x6B1C => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.alu_or(0x68);
                g.tick(8); g.push16(0x6B22); g.pc = 0x0038; return;
            }
            0x6B22 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(12); g.write8(0x2C18, (g.sp & 0xFF) as u8); g.write8(0x2C19, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x6B1B;
                if g.should_yield() { return; }
                continue;
            }
            0x6B2F => {
                g.tick(4); g.op_rrca();
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x6B1C;
                if g.should_yield() { return; }
                continue;
            }
            0x6B3C => {
                g.tick(4); g.op_rrca();
                g.tick(4); g.write8(g.de(), g.a);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6B3F;
                if g.should_yield() { return; }
                continue;
            }
            0x6B3F => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.c = 0x12;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6B45;
                if g.should_yield() { return; }
                continue;
            }
            0x6B45 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); g.write8(g.de(), g.a);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6B4B;
                if g.should_yield() { return; }
                continue;
            }
            0x6B4B => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.pc = 0x6B4C;
                if g.should_yield() { return; }
            }
            0x6B4C => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); g.write8(g.de(), g.a);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6B51;
                if g.should_yield() { return; }
                continue;
            }
            0x6B51 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); g.write8(g.de(), g.a);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6B57;
                if g.should_yield() { return; }
                continue;
            }
            0x6B57 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.push16(0x6B5D); g.pc = 0x0038; return;
            }
            0x6B5D => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6B63;
                if g.should_yield() { return; }
                continue;
            }
            0x6B63 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6B69;
                if g.should_yield() { return; }
                continue;
            }
            0x6B69 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(8); g.alu_cp(0x0D);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6B75;
                if g.should_yield() { return; }
                continue;
            }
            0x6B75 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.c = 0x0D;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6B7B;
                if g.should_yield() { return; }
                continue;
            }
            0x6B7B => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.op_rrca();
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6B81;
                if g.should_yield() { return; }
                continue;
            }
            0x6B81 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.op_rrca();
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6B87;
                if g.should_yield() { return; }
                continue;
            }
            0x6B87 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.c = 0x0C;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6B8D;
                if g.should_yield() { return; }
                continue;
            }
            0x6B8D => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6B93;
                if g.should_yield() { return; }
                continue;
            }
            0x6B93 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6B99;
                if g.should_yield() { return; }
                continue;
            }
            0x6B99 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6B9F;
                if g.should_yield() { return; }
                continue;
            }
            0x6B9F => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6BA5;
                if g.should_yield() { return; }
                continue;
            }
            0x6BA5 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.op_rlca();
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6BAB;
                if g.should_yield() { return; }
                continue;
            }
            0x6BAB => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); g.op_rlca();
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6BB1;
                if g.should_yield() { return; }
                continue;
            }
            0x6BB1 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); g.op_rlca();
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6BB7;
                if g.should_yield() { return; }
                continue;
            }
            0x6BB7 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); g.op_rlca();
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6BBD;
                if g.should_yield() { return; }
                continue;
            }
            0x6BBD => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.c = 0x07;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6BC3;
                if g.should_yield() { return; }
                continue;
            }
            0x6BC3 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rlca();
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6BC9;
                if g.should_yield() { return; }
                continue;
            }
            0x6BC9 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.op_rrca();
                g.tick(8); g.b = 0xD0;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.c = 0x06;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6BD5;
                if g.should_yield() { return; }
                continue;
            }
            0x6BD5 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(8); g.b = 0xD0;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(8); g.b = 0xFD;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(8); g.b = 0xD0;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(8); g.b = 0xD0;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(12); g.set_bc(0x0DD0);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(12); g.set_bc(0x0DD0);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(12); g.set_bc(0x0DD0);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(12); g.set_bc(0x0DD0);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.c = 0x01;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6C0B;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3c_6c0b(g: &mut Gb) {
    loop {
        match g.pc {
            0x6C0B => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.op_rrca();
                g.tick(12); g.set_bc(0x0DD0);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0x4500, (g.sp & 0xFF) as u8); g.write8(0x4501, (g.sp >> 8) as u8);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); g.do_stop(); g.pc = 0x6C1C; return;
            }
            0x6C1C => {
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(8); g.c = 0x03;
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); g.op_rrca();
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(8); g.c = 0x10;
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); g.do_stop(); g.pc = 0x6C46; return;
            }
            0x6C46 => {
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); g.op_rlca();
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.pc = 0x6C50;
                if g.should_yield() { return; }
            }
            0x6C50 => {
                g.tick(12); g.write8(0x9F0F, (g.sp & 0xFF) as u8); g.write8(0x9F10, (g.sp >> 8) as u8);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); g.op_rrca();
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(8); g.push16(0x6C5D); g.pc = 0x0038; return;
            }
            0x6C5D => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.pc = 0x6C5E;
                if g.should_yield() { return; }
            }
            0x6C5E => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x6C50;
                if g.should_yield() { return; }
                continue;
            }
            0x6C6A => {
                g.tick(12); g.set_bc(0x310A);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x6C71); g.pc = 0x0038; return;
            }
            0x6C71 => {
                g.tick(4); g.op_rrca();
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x6C5E;
                if g.should_yield() { return; }
                continue;
            }
            0x6C8B => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(12); g.set_de(0x1804);
                g.tick(16); g.sp = g.alu_add_sp(0x65);
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rrca();
                g.tick(12); g.set_bc(0xAF07);
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(12); g.set_bc(0x120A);
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); g.op_rlca();
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.pc = 0x6CA9;
                if g.should_yield() { return; }
            }
            0x6CA9 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(12); g.set_bc(0x0705);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); g.op_rlca();
                g.tick(12); g.set_bc(0x0716);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(8); g.push16(0x6CB6); g.pc = 0x0038; return;
            }
            0x6CB6 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x6CA9;
                if g.should_yield() { return; }
                continue;
            }
            0x6CC3 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x6CF4;
                if g.should_yield() { return; }
                continue;
            }
            0x6CD0 => {
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x6CE1);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(16); g.push16(0x6CDD); g.pc = 0x3E98; return;
            }
            0x6CDD => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6CEB => {
                g.tick(8); g.a = 0x00;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6CEE => {
                g.tick(16); g.push16(0x6CF1); g.pc = 0x3E6D; return;
            }
            0x6CF1 => {
                g.tick(8); g.alu_and(0x01);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6CF4 => {
                g.tick(16); g.push16(0x6CF7); g.pc = 0x3E6D; return;
            }
            0x6CF7 => {
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_cp(0x55);
                g.tick(8); g.b = 0x00;
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6CFE;
                if g.should_yield() { return; }
                continue;
            }
            0x6CFE => {
                g.tick(8); g.alu_cp(0xAA);
                g.tick(8); g.b = 0x01;
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6D03;
                if g.should_yield() { return; }
                continue;
            }
            0x6D03 => {
                g.tick(8); g.b = 0x02;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6D06 => {
                g.tick(16); g.push16(0x6D09); g.pc = 0x3E6D; return;
            }
            0x6D09 => {
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6D0C => {
                g.tick(12); g.set_hl(0x6D31);
                g.tick(12); g.a = g.read8(0xCD5B);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.a = 0x09;
                g.tick(16); g.push16(0x6D1A); g.pc = 0x3A74; return;
            }
            0x6D1A => {
                g.tick(16); g.push16(0x6D1D); g.pc = 0x3A74; return;
            }
            0x6D1D => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x6D25); g.pc = 0x6CD0; return;
            }
            0x6D25 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD743, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD744, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

