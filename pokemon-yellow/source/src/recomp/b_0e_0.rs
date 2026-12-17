// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x0E (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_0e_40cc(g: &mut Gb) {
    loop {
        match g.pc {
            0x40CC => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.op_rrca();
                g.tick(4);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x40D1;
                if g.should_yield() { return; }
                continue;
            }
            0x40D1 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x412F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40D5;
                if g.should_yield() { return; }
                continue;
            }
            0x40D5 => {
                g.tick(4);
                g.pc = 0x40D6;
                if g.should_yield() { return; }
            }
            0x40D6 => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x40D7;
                if g.should_yield() { return; }
                continue;
            }
            0x40D7 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4);
                g.tick(8); g.push16(0x40DD); g.pc = 0x0038; return;
            }
            0x40DD => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.h = 0x30;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x40E3); g.pc = 0x0038; return;
            }
            0x40E3 => {
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_daa();
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x40E9); g.pc = 0x0038; return;
            }
            0x40E9 => {
                g.tick(8); g.e = 0x28;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); g.op_rrca();
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.push16(0x40EF); g.pc = 0x0038; return;
            }
            0x40EF => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); g.op_rlca();
                g.tick(8); g.push16(0x40F5); g.pc = 0x0038; return;
            }
            0x40F5 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(8); g.c = 0x07;
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x40FB;
                if g.should_yield() { return; }
                continue;
            }
            0x40FB => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x4101); g.pc = 0x0038; return;
            }
            0x4101 => {
                g.tick(8); g.e = 0x2C;
                g.tick(4); g.op_rra();
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4);
                g.tick(8); g.push16(0x4107); g.pc = 0x0038; return;
            }
            0x4107 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x410D); g.pc = 0x0038; return;
            }
            0x410D => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x413D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x410F;
                if g.should_yield() { return; }
                continue;
            }
            0x410F => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x4113); g.pc = 0x0038; return;
            }
            0x4113 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4117;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4117;
                if g.should_yield() { return; }
                continue;
            }
            0x4117 => {
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); g.op_rrca();
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x414D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x411C;
                if g.should_yield() { return; }
                continue;
            }
            0x411C => {
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12); g.sp = 0x0129;
                g.tick(4);
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.sp = g.sp.wrapping_add(1);
                g.tick(4); let v_t = g.l; g.b = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4133;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4130;
                if g.should_yield() { return; }
                continue;
            }
            0x412F => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.pc = 0x4130;
                if g.should_yield() { return; }
            }
            0x4130 => {
                g.tick(8); g.push16(0x4131); g.pc = 0x0038; return;
            }
            0x4131 => {
                g.tick(8); g.e = 0x34;
                g.pc = 0x4133;
                if g.should_yield() { return; }
            }
            0x4133 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x414A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4136;
                if g.should_yield() { return; }
                continue;
            }
            0x4136 => {
                g.tick(8); g.push16(0x4137); g.pc = 0x0038; return;
            }
            0x4137 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.push16(0x413D); g.pc = 0x0038; return;
            }
            0x413D => {
                g.tick(4); g.op_rrca();
                g.tick(8); g.write8(g.hl(), 0x2E);
                g.tick(4);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.push16(0x4143); g.pc = 0x0038; return;
            }
            0x4143 => {
                g.tick(8); g.e = 0x37;
                g.tick(4);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x415D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4148;
                if g.should_yield() { return; }
                continue;
            }
            0x4148 => {
                g.tick(8); g.push16(0x4149); g.pc = 0x0038; return;
            }
            0x4149 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.pc = 0x414A;
                if g.should_yield() { return; }
            }
            0x414A => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x414C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x414C;
                if g.should_yield() { return; }
                continue;
            }
            0x414C => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.pc = 0x414D;
                if g.should_yield() { return; }
            }
            0x414D => {
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if g.flag_z() {
                    g.tick(16); g.push16(0x4151); g.pc = 0x3905; return;
                }
                g.tick(12);
                g.pc = 0x4151;
                if g.should_yield() { return; }
                continue;
            }
            0x4151 => {
                g.tick(4);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(8); g.push16(0x4155); g.pc = 0x0038; return;
            }
            0x4155 => {
                g.tick(4); g.op_rrca();
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.push16(0x415B); g.pc = 0x0038; return;
            }
            0x415B => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(8); g.sp = g.sp.wrapping_sub(1);
                g.pc = 0x415D;
                if g.should_yield() { return; }
            }
            0x415D => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.h; g.c = v_t;
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(12);
                g.pc = 0x4166;
                if g.should_yield() { return; }
                continue;
            }
            0x4166 => {
                g.tick(8); g.push16(0x4167); g.pc = 0x0038; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0e_4167(g: &mut Gb) {
    loop {
        match g.pc {
            0x4167 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(8); g.push16(0x416D); g.pc = 0x0038; return;
            }
            0x416D => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.a = 0x44;
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.push16(0x4173); g.pc = 0x0038; return;
            }
            0x4173 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4);
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(8); g.push16(0x417F); g.pc = 0x0038; return;
            }
            0x417F => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(8); g.push16(0x4185); g.pc = 0x0038; return;
            }
            0x4185 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.d; g.b = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x41D9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4189;
                if g.should_yield() { return; }
                continue;
            }
            0x4189 => {
                g.tick(12); g.set_bc(0x19CC);
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(12); g.set_bc(0x14E5);
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4);
                g.tick(12); g.set_bc(0xFF01);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(12); g.set_bc(0xFF01);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4);
                g.tick(8); g.push16(0x41A3); g.pc = 0x0038; return;
            }
            0x41A3 => {
                g.tick(4); g.op_rrca();
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.d = 0xFF;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41C4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41AE;
                if g.should_yield() { return; }
                continue;
            }
            0x41AE => {
                g.tick(8); g.push16(0x41AF); g.pc = 0x0038; return;
            }
            0x41AF => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4);
                g.tick(8); g.d = 0xE5;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x41BB); g.pc = 0x0038; return;
            }
            0x41BB => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4208;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41BD;
                if g.should_yield() { return; }
                continue;
            }
            0x41BD => {
                g.tick(4);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.d = 0xF2;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.h; g.c = v_t;
                g.tick(4); g.op_daa();
                g.pc = 0x41C4;
                if g.should_yield() { return; }
            }
            0x41C4 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.d = 0xFF;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4);
                g.tick(8); g.d = 0xBF;
                g.tick(8); g.e = 0x4F;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41D7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41D7;
                if g.should_yield() { return; }
                continue;
            }
            0x41D2 => {
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(8); g.e = 0x4F;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41D7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41D7;
                if g.should_yield() { return; }
                continue;
            }
            0x41D7 => {
                g.tick(8); g.d = 0xBF;
                g.pc = 0x41D9;
                if g.should_yield() { return; }
            }
            0x41D9 => {
                g.tick(4); g.op_rrca();
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.d = 0xFF;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4);
                g.tick(4); g.op_rlca();
                g.tick(4); g.a = g.read8(0xFF00 | (g.c as u16));
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4239;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41E7;
                if g.should_yield() { return; }
                continue;
            }
            0x41E7 => {
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(12); g.set_bc(0xFF1A);
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.e; g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.op_rrca();
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(4); g.op_rrca();
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(8); g.b = 0x28;
                g.tick(4); g.op_rla();
                g.tick(8); g.push16(0x41F7); g.pc = 0x0038; return;
            }
            0x41F7 => {
                g.tick(8); g.e = 0x55;
                g.tick(8); g.b = 0x5F;
                g.tick(4); g.op_rla();
                g.tick(8); g.push16(0x41FD); g.pc = 0x0038; return;
            }
            0x41FD => {
                g.tick(4); g.op_rrca();
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4);
                g.tick(4); g.op_rla();
                g.tick(8); g.push16(0x4203); g.pc = 0x0038; return;
            }
            0x4203 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.b = 0x78;
                g.tick(4); g.op_rla();
                g.pc = 0x4208;
                if g.should_yield() { return; }
            }
            0x4208 => {
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.l; g.alu_and(v_t);
                g.tick(4); g.op_rrca();
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.push16(0x4215); g.pc = 0x0038; return;
            }
            0x4215 => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(8); g.h = 0x01;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.h; g.c = v_t;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4);
                g.tick(4); g.op_daa();
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.push16(0x4221); g.pc = 0x0038; return;
            }
            0x4221 => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.h; g.e = v_t;
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4227;
                if g.should_yield() { return; }
                continue;
            }
            0x4227 => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(12);
                g.pc = 0x422C;
                if g.should_yield() { return; }
                continue;
            }
            0x422C => {
                g.tick(8); g.push16(0x422D); g.pc = 0x0038; return;
            }
            0x422D => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(12);
                g.pc = 0x4232;
                if g.should_yield() { return; }
                continue;
            }
            0x4232 => {
                g.tick(8); g.push16(0x4233); g.pc = 0x0038; return;
            }
            0x4233 => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4237;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4237;
                if g.should_yield() { return; }
                continue;
            }
            0x4237 => {
                g.tick(12);
                g.pc = 0x41D2;
                if g.should_yield() { return; }
                continue;
            }
            0x4239 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4);
                g.tick(12);
                g.pc = 0x423E;
                if g.should_yield() { return; }
                continue;
            }
            0x423E => {
                g.tick(8); g.push16(0x423F); g.pc = 0x0038; return;
            }
            0x423F => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42A2;
                    return;
                }
                g.tick(8);
                g.pc = 0x4241;
                if g.should_yield() { return; }
                continue;
            }
            0x4241 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4);
                g.tick(12);
                g.pc = 0x4244;
                if g.should_yield() { return; }
                continue;
            }
            0x4244 => {
                g.tick(8); g.push16(0x4245); g.pc = 0x0038; return;
            }
            0x4245 => {
                g.tick(8); g.e = 0x62;
                g.tick(4);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x424A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x424A;
                if g.should_yield() { return; }
                continue;
            }
            0x424A => {
                g.tick(8); g.push16(0x424B); g.pc = 0x0038; return;
            }
            0x424B => {
                g.tick(8); g.e = 0x63;
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4);
                g.tick(8); g.push16(0x4251); g.pc = 0x0038; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0e_4251(g: &mut Gb) {
    loop {
        match g.pc {
            0x4251 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4);
                g.tick(12);
                g.pc = 0x4256;
                if g.should_yield() { return; }
                continue;
            }
            0x4256 => {
                g.tick(8); g.push16(0x4257); g.pc = 0x0038; return;
            }
            0x4257 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.l; g.h = v_t;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(4);
                g.tick(12); g.write8(0x0FFF, (g.sp & 0xFF) as u8); g.write8(0x1000, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x4263); g.pc = 0x0038; return;
            }
            0x4263 => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.sp = g.sp.wrapping_sub(1);
                g.tick(4);
                g.tick(4);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4269;
                if g.should_yield() { return; }
                continue;
            }
            0x4269 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42D3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x426B;
                if g.should_yield() { return; }
                continue;
            }
            0x426B => {
                g.tick(4); g.op_rrca();
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x426F); g.pc = 0x0038; return;
            }
            0x426F => {
                g.tick(4); g.op_rrca();
                g.tick(4); let v_t = g.c; g.l = v_t;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4273;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4273;
                if g.should_yield() { return; }
                continue;
            }
            0x4273 => {
                g.tick(4);
                g.tick(8); g.push16(0x4275); g.pc = 0x0038; return;
            }
            0x4275 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.d; g.l = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x427B); g.pc = 0x0038; return;
            }
            0x427B => {
                g.tick(8); g.e = 0x6B;
                g.tick(4); g.op_rrca();
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x4281); g.pc = 0x0038; return;
            }
            0x4281 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.h; g.l = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(4);
                g.tick(8); g.push16(0x4287); g.pc = 0x0038; return;
            }
            0x4287 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4);
                g.tick(12); g.sp = 0x0800;
                g.tick(8); g.push16(0x428D); g.pc = 0x0038; return;
            }
            0x428D => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(8); g.push16(0x4293); g.pc = 0x0038; return;
            }
            0x4293 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4304;
                    return;
                }
                g.tick(8);
                g.pc = 0x4295;
                if g.should_yield() { return; }
                continue;
            }
            0x4295 => {
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x4299); g.pc = 0x0038; return;
            }
            0x4299 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x430B;
                    return;
                }
                g.tick(8);
                g.pc = 0x429B;
                if g.should_yield() { return; }
                continue;
            }
            0x429B => {
                g.tick(8); g.sp = g.sp.wrapping_add(1);
                g.tick(4);
                g.tick(12);
                g.pc = 0x429E;
                if g.should_yield() { return; }
                continue;
            }
            0x429E => {
                g.tick(8); g.push16(0x429F); g.pc = 0x0038; return;
            }
            0x429F => {
                g.tick(8); g.e = 0x71;
                g.tick(4);
                g.pc = 0x42A2;
                if g.should_yield() { return; }
            }
            0x42A2 => {
                g.tick(4);
                g.tick(12);
                g.pc = 0x42A4;
                if g.should_yield() { return; }
                continue;
            }
            0x42A4 => {
                g.tick(8); g.push16(0x42A5); g.pc = 0x0038; return;
            }
            0x42A5 => {
                g.tick(8); g.e = 0x72;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.push16(0x42AB); g.pc = 0x0038; return;
            }
            0x42AB => {
                g.tick(8); g.e = 0x73;
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4);
                g.tick(12);
                g.pc = 0x42B0;
                if g.should_yield() { return; }
                continue;
            }
            0x42B0 => {
                g.tick(8); g.push16(0x42B1); g.pc = 0x0038; return;
            }
            0x42B1 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x42B7); g.pc = 0x0038; return;
            }
            0x42B7 => {
                g.tick(8); g.e = 0x75;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x42BD); g.pc = 0x0038; return;
            }
            0x42BD => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.pc = 0x42BF; g.do_halt(); return;
            }
            0x42BF => {
                g.tick(4); let v_t = g.e; g.d = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x42C3); g.pc = 0x0038; return;
            }
            0x42C3 => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(8); g.push16(0x42C9); g.pc = 0x0038; return;
            }
            0x42C9 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4);
                g.tick(8); g.push16(0x42CF); g.pc = 0x0038; return;
            }
            0x42CF => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4);
                g.tick(4);
                g.pc = 0x42D3;
                if g.should_yield() { return; }
            }
            0x42D3 => {
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12); g.write8(0x1EFF, (g.sp & 0xFF) as u8); g.write8(0x1F00, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12); g.set_hl(0x0314);
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.set_hl(0x0341);
                g.tick(8); g.push16(0x42E7); g.pc = 0x0038; return;
            }
            0x42E7 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(4); g.op_rra();
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x42ED;
                if g.should_yield() { return; }
                continue;
            }
            0x42ED => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.pc = 0x42EF;
                if g.should_yield() { return; }
            }
            0x42EF => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x42F3;
                if g.should_yield() { return; }
                continue;
            }
            0x42F3 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(8); g.push16(0x42F9); g.pc = 0x0038; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0e_42f9(g: &mut Gb) {
    loop {
        match g.pc {
            0x42F9 => {
                g.tick(4); g.op_rrca();
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(12); g.set_de(0x003C);
                g.pc = 0x4304;
                if g.should_yield() { return; }
            }
            0x4304 => {
                g.tick(8); g.push16(0x4305); g.pc = 0x0038; return;
            }
            0x4305 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); g.op_daa();
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x430B); g.pc = 0x0038; return;
            }
            0x430B => {
                g.tick(4); g.op_rrca();
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4);
                g.tick(8); g.push16(0x4311); g.pc = 0x0038; return;
            }
            0x4311 => {
                g.tick(4); g.op_rrca();
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4);
                g.tick(8); g.push16(0x4317); g.pc = 0x0038; return;
            }
            0x4317 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4);
                g.tick(12);
                g.pc = 0x431C;
                if g.should_yield() { return; }
                continue;
            }
            0x431C => {
                g.tick(8); g.push16(0x431D); g.pc = 0x0038; return;
            }
            0x431D => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(8); g.d = 0x00;
                g.tick(12);
                g.pc = 0x42EF;
                return;
            }
            0x4B26 => {
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.op_rrca();
                g.tick(8); g.alu_adc(0xA6);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4);
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(12); g.set_bc(0x2D01);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16); g.sp = g.alu_add_sp(0x51);
                g.tick(4); g.write8(g.bc(), g.a);
                g.pc = 0x4B42;
                if g.should_yield() { return; }
            }
            0x4B42 => {
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); g.op_rrca();
                g.tick(8); g.alu_adc(0xA6);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4);
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B9A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B54;
                if g.should_yield() { return; }
                continue;
            }
            0x4B54 => {
                g.tick(8); g.d = 0x03;
                g.tick(8); g.push16(0x4B57); g.pc = 0x0038; return;
            }
            0x4B57 => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(8); g.d = 0x4A;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4B26;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B66;
                if g.should_yield() { return; }
                continue;
            }
            0x4B5E => {
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4B26;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B66;
                if g.should_yield() { return; }
                continue;
            }
            0x4B66 => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(12); g.write8(0x0006, (g.sp & 0xFF) as u8); g.write8(0x0007, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(8); g.d = 0x03;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.e; g.alu_xor(v_t);
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(8); g.d = 0x4A;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4B42;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B82;
                if g.should_yield() { return; }
                continue;
            }
            0x4B7A => {
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4B42;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B82;
                if g.should_yield() { return; }
                continue;
            }
            0x4B82 => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(12); g.write8(0x0006, (g.sp & 0xFF) as u8); g.write8(0x0007, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.pc = 0x4B89;
                if g.should_yield() { return; }
            }
            0x4B89 => {
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4);
                g.tick(8); g.d = 0x03;
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x4B96;
                if g.should_yield() { return; }
            }
            0x4B96 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(8); g.sp = g.sp.wrapping_add(1);
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.pc = 0x4B9A;
                if g.should_yield() { return; }
            }
            0x4B9A => {
                g.tick(4); let v_t = g.h; g.alu_and(v_t);
                g.tick(4); let v_t = g.e; g.b = v_t;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4B5E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B9E;
                if g.should_yield() { return; }
                continue;
            }
            0x4B9E => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(12); g.write8(0x0006, (g.sp & 0xFF) as u8); g.write8(0x0007, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.b; g.c = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BCD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BA5;
                if g.should_yield() { return; }
                continue;
            }
            0x4BA5 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(8); g.sp = g.sp.wrapping_add(1);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(12);
                g.pc = 0x4B7A;
                if g.should_yield() { return; }
                continue;
            }
            0x4BCD => {
                g.tick(8); g.sp = g.sp.wrapping_add(1);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4BF3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BD0;
                if g.should_yield() { return; }
                continue;
            }
            0x4BD0 => {
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4);
                g.tick(12);
                g.pc = 0x4B96;
                if g.should_yield() { return; }
                continue;
            }
            0x4BF3 => {
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4BF4;
                if g.should_yield() { return; }
                continue;
            }
            0x4BF4 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4);
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.h; g.c = v_t;
                g.tick(12); g.set_hl(0x006F);
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_and(v_t);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.op_rrca();
                g.tick(8); g.alu_adc(0x2E);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4C10;
                if g.should_yield() { return; }
                continue;
            }
            0x4C10 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4);
                g.tick(4); let v_t = g.h; g.c = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0x006F);
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); g.op_rrca();
                g.tick(8); g.alu_adc(0x2E);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4C2C;
                if g.should_yield() { return; }
                continue;
            }
            0x4C2C => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.pc = 0x4C2D;
                if g.should_yield() { return; }
            }
            0x4C2D => {
                g.tick(4);
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(1, v_t);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(8); g.write8(0xFF03, g.a);
                g.tick(12); g.write8(0xE3C0, (g.sp & 0xFF) as u8); g.write8(0xE3C1, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x0002, (g.sp & 0xFF) as u8); g.write8(0x0003, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4C54;
                if g.should_yield() { return; }
                continue;
            }
            0x4C54 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.h; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.h; g.c = v_t;
                g.tick(4); let v_t = g.e; g.d = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); g.op_daa();
                g.tick(4); g.op_rla();
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4);
                g.tick(8); g.write8(0xFF43, g.a);
                g.tick(12); g.write8(0xE3C0, (g.sp & 0xFF) as u8); g.write8(0xE3C1, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x0002, (g.sp & 0xFF) as u8); g.write8(0x0003, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); g.op_rrca();
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C82;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C6D;
                if g.should_yield() { return; }
                continue;
            }
            0x4C6D => {
                g.tick(12);
                g.pc = 0x4C2D;
                if g.should_yield() { return; }
                continue;
            }
            0x4C82 => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(8); g.e = 0x50;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(12);
                g.pc = 0x4CD6;
                if g.should_yield() { return; }
                continue;
            }
            0x4CD6 => {
                g.tick(4); let v_t = g.e; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4D56;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CE5;
                if g.should_yield() { return; }
                continue;
            }
            0x4CE5 => {
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_xor(v_t);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(12); g.write8(0xC3C0, (g.sp & 0xFF) as u8); g.write8(0xC3C1, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x000E, (g.sp & 0xFF) as u8); g.write8(0x000F, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.pc = 0x4CFD;
                return;
            }
            0x4D48 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.push16(0x4D52); g.pc = 0x0020; return;
            }
            0x4D52 => {
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sbc(v_t);
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.pc = 0x4D56;
                if g.should_yield() { return; }
            }
            0x4D56 => {
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(8); g.a = 0x00;
                g.tick(4);
                g.tick(8); g.write8(0xFFFF, g.a);
                g.tick(12); g.write8(0x82C0, (g.sp & 0xFF) as u8); g.write8(0x82C1, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x0032, (g.sp & 0xFF) as u8); g.write8(0x0033, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.alu_add_hl(g.de());
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4D6C;
                    return;
                }
                g.tick(8);
                g.pc = 0x4D69;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0e_4d69(g: &mut Gb) {
    loop {
        match g.pc {
            0x4D69 => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.pc = 0x4D6C;
                if g.should_yield() { return; }
            }
            0x4D6C => {
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(12); g.set_bc(0x0032);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); let v_t = g.l; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(12); g.set_bc(0x8B32);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(8); g.e = 0x41;
                g.tick(4);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DCD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DA0;
                if g.should_yield() { return; }
                continue;
            }
            0x4DA0 => {
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(12); g.set_hl(0x006E);
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DEF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DB0;
                if g.should_yield() { return; }
                continue;
            }
            0x4DB0 => {
                g.tick(12); g.write8(0x4BE0, (g.sp & 0xFF) as u8); g.write8(0x4BE1, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.h; g.alu_or(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4D48;
                    return;
                }
                g.tick(8);
                g.pc = 0x4DC8;
                if g.should_yield() { return; }
                continue;
            }
            0x4DC8 => {
                g.tick(8); g.a = 0x05;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E4B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DCC;
                if g.should_yield() { return; }
                continue;
            }
            0x4DCC => {
                g.tick(12); g.write8(0x4BE0, (g.sp & 0xFF) as u8); g.write8(0x4BE1, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4);
                g.tick(4); let v_t = g.h; g.e = v_t;
                g.tick(8); g.e = 0x23;
                g.tick(8); g.e = 0x50;
                g.tick(4);
                g.tick(12); g.write8(0xBE03, (g.sp & 0xFF) as u8); g.write8(0xBE04, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_or(v_t);
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.l; g.h = v_t;
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DE8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DE8;
                if g.should_yield() { return; }
                continue;
            }
            0x4DCD => {
                g.tick(8); g.write8(0xFF4B, g.a);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4);
                g.tick(4); let v_t = g.h; g.e = v_t;
                g.tick(8); g.e = 0x23;
                g.tick(8); g.e = 0x50;
                g.tick(4);
                g.tick(12); g.write8(0xBE03, (g.sp & 0xFF) as u8); g.write8(0xBE04, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_or(v_t);
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.l; g.h = v_t;
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DE8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DE8;
                if g.should_yield() { return; }
                continue;
            }
            0x4DE8 => {
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.d; g.l = v_t;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4);
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.pc = 0x4DEF;
                if g.should_yield() { return; }
            }
            0x4DEF => {
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0x5A03, (g.sp & 0xFF) as u8); g.write8(0x5A04, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.l; g.h = v_t;
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E04;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E04;
                if g.should_yield() { return; }
                continue;
            }
            0x4E04 => {
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.d; g.l = v_t;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(12); g.write8(0x2D03, (g.sp & 0xFF) as u8); g.write8(0x2D04, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.e = 0x5B;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.h; g.e = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.l; g.h = v_t;
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_t = g.a; g.alu_sbc(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.l = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.e = 0x05;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_t = g.h; g.l = v_t;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(12); g.set_hl(0x0067);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(12); g.write8(0x8ACE, (g.sp & 0xFF) as u8); g.write8(0x8ACF, (g.sp >> 8) as u8);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4E40;
                if g.should_yield() { return; }
                continue;
            }
            0x4E40 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4E73;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E46;
                if g.should_yield() { return; }
                continue;
            }
            0x4E46 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(12);
                g.pc = 0x4E62;
                if g.should_yield() { return; }
                continue;
            }
            0x4E4B => {
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.e = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_bc(0x005F);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.op_rrca();
                g.tick(8); g.a = g.read8(0xFF87);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.pc = 0x4E62;
                if g.should_yield() { return; }
            }
            0x4E62 => {
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x4E7E;
                if g.should_yield() { return; }
                continue;
            }
            0x4E73 => {
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); g.op_rrca();
                g.tick(8); g.a = g.read8(0xFF87);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(8); g.e = 0x69;
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.pc = 0x4E7E;
                if g.should_yield() { return; }
            }
            0x4E7E => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_and(v_t);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(12); g.write8(0x02C0, (g.sp & 0xFF) as u8); g.write8(0x02C1, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x0036, (g.sp & 0xFF) as u8); g.write8(0x0037, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_adc(0x77);
                g.tick(4); let v_t = g.c; g.alu_and(v_t);
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4); let v_t = g.c; g.alu_and(v_t);
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_and(v_t);
                g.tick(4);
                g.tick(12); g.write8(0x02C0, (g.sp & 0xFF) as u8); g.write8(0x02C1, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x0036, (g.sp & 0xFF) as u8); g.write8(0x0037, (g.sp >> 8) as u8);
                g.tick(4);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4ED3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EB5;
                if g.should_yield() { return; }
                continue;
            }
            0x4EB5 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(4); g.op_rla();
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x4EC1; return;
            }
            0x4EC1 => {
                g.tick(12); g.set_hl(0x0067);
                g.tick(4);
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EC9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EC8;
                if g.should_yield() { return; }
                continue;
            }
            0x4EC8 => {
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.pc = 0x4EC9;
                if g.should_yield() { return; }
            }
            0x4EC9 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.l; g.h = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.pc = 0x4ED3;
                if g.should_yield() { return; }
            }
            0x4ED3 => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); g.op_rla();
                g.tick(4); g.op_rla();
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(8); g.c = 0x67;
                g.tick(4);
                g.tick(4); let v_t = g.b; g.l = v_t;
                g.tick(12); g.set_hl(0x3167);
                g.tick(4);
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F25;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EE4;
                if g.should_yield() { return; }
                continue;
            }
            0x4EE4 => {
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8);
                let v_t = g.b; g.cb_bit(3, v_t);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F3E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EEE;
                if g.should_yield() { return; }
                continue;
            }
            0x4EEE => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F2C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EF0;
                if g.should_yield() { return; }
                continue;
            }
            0x4EF0 => {
                g.tick(8); g.d = 0x18;
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F03;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F00;
                if g.should_yield() { return; }
                continue;
            }
            0x4F00 => {
                g.tick(12); g.write8(0x1BF0, (g.sp & 0xFF) as u8); g.write8(0x1BF1, (g.sp >> 8) as u8);
                g.pc = 0x4F03;
                if g.should_yield() { return; }
            }
            0x4F03 => {
                g.tick(4); let v_t = g.b; g.l = v_t;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.d = 0x18;
                g.pc = 0x4F0E;
                if g.should_yield() { return; }
            }
            0x4F0E => {
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                if !g.flag_c() {
                    g.tick(16); g.push16(0x4F12); g.pc = 0xF277; return;
                }
                g.tick(12);
                g.pc = 0x4F12;
                if g.should_yield() { return; }
                continue;
            }
            0x4F12 => {
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.tick(4); let v_t = g.l; g.alu_or(v_t);
                g.tick(4); let v_t = g.e; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F5F;
                    return;
                }
                g.tick(8);
                g.pc = 0x4F1C;
                if g.should_yield() { return; }
                continue;
            }
            0x4F1C => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4F0E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F1E;
                if g.should_yield() { return; }
                continue;
            }
            0x4F1E => {
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_t = g.b; g.l = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4);
                g.tick(4); let v_t = g.b; g.l = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.pc = 0x4F25;
                if g.should_yield() { return; }
            }
            0x4F25 => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F2D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F29;
                if g.should_yield() { return; }
                continue;
            }
            0x4F29 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.pc = 0x4F2C;
                if g.should_yield() { return; }
            }
            0x4F2C => {
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.pc = 0x4F2D;
                if g.should_yield() { return; }
            }
            0x4F2D => {
                if g.flag_c() {
                    g.tick(16); g.push16(0x4F30); g.pc = 0xF760; return;
                }
                g.tick(12);
                g.pc = 0x4F30;
                if g.should_yield() { return; }
                continue;
            }
            0x4F30 => {
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.op_rrca();
                g.tick(8); g.alu_adc(0xA2);
                g.tick(12); g.write8(0x0022, (g.sp & 0xFF) as u8); g.write8(0x0023, (g.sp >> 8) as u8);
                g.pc = 0x4F3E;
                if g.should_yield() { return; }
            }
            0x4F3E => {
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(8); g.d = 0x70;
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(4); g.op_daa();
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(4);
                g.tick(4); g.op_rrca();
                g.tick(8); g.alu_adc(0xA2);
                g.tick(12); g.write8(0x0022, (g.sp & 0xFF) as u8); g.write8(0x0023, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.d; g.l = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.pc = 0x4F5F;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0e_4f5f(g: &mut Gb) {
    loop {
        match g.pc {
            0x4F5F => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.set_bc(0x2D01);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.push16(0x4F66); g.pc = 0x0020; return;
            }
            0x4F66 => {
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(12);
                g.pc = 0x4FCB;
                if g.should_yield() { return; }
                continue;
            }
            0x4FCB => {
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.l; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(4); let v_t = g.d; g.l = v_t;
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4FD8;
                if g.should_yield() { return; }
                continue;
            }
            0x4FD8 => {
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(12); g.set_hl(0x7C7B);
                g.tick(4);
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5020;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FE0;
                if g.should_yield() { return; }
                continue;
            }
            0x4FE0 => {
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.e = 0x04;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(4);
                g.tick(8); g.e = 0x00;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(8); g.write8(0xFF03, g.a);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(8); g.push16(0x4FFE); g.pc = 0x0008; return;
            }
            0x4FFE => {
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4);
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.a = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5035;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5008;
                if g.should_yield() { return; }
                continue;
            }
            0x5008 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(16); g.push16(0x500E); g.pc = 0x0077; return;
                }
                g.tick(12);
                g.pc = 0x500E;
                if g.should_yield() { return; }
                continue;
            }
            0x500E => {
                g.tick(4);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(8); g.e = 0x17;
                g.tick(4); g.op_daa();
                g.tick(4); g.op_rra();
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.push16(0x5018); g.pc = 0x0038; return;
            }
            0x5012 => {
                g.tick(4); g.op_rla();
                g.tick(4); g.op_daa();
                g.tick(4); g.op_rra();
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.push16(0x5018); g.pc = 0x0038; return;
            }
            0x5018 => {
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(8); g.push16(0x501A); g.pc = 0x0008; return;
            }
            0x501A => {
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4);
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0x0505);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.e = 0xFF;
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(12); let v_w = g.alu_add_sp(0x4C); g.set_hl(v_w);
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(12); g.set_bc(0x0027);
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x5035;
                if g.should_yield() { return; }
            }
            0x5020 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.e = 0xFF;
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(12); let v_w = g.alu_add_sp(0x4C); g.set_hl(v_w);
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(12); g.set_bc(0x0027);
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x5035;
                if g.should_yield() { return; }
            }
            0x5035 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.alu_or(v_t);
                g.tick(8); g.alu_add_hl(g.sp);
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4);
                g.tick(8); g.d = 0x16;
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_and(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(8); g.a = 0x7B;
                g.tick(4); let v_t = g.h; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_and(v_t);
                g.tick(4); let v_t = g.e; g.b = v_t;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5012;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5052;
                if g.should_yield() { return; }
                continue;
            }
            0x5052 => {
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(12); g.write8(0x0006, (g.sp & 0xFF) as u8); g.write8(0x0007, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.e = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x505D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x505D;
                if g.should_yield() { return; }
                continue;
            }
            0x505D => {
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(8); g.push16(0x506E); g.pc = 0x0000; return;
            }
            0x506E => {
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4);
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(8); g.e = 0x28;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.e; g.d = v_t;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_and(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50C7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5088;
                if g.should_yield() { return; }
                continue;
            }
            0x5088 => {
                g.tick(12); g.write8(0xC2C0, (g.sp & 0xFF) as u8); g.write8(0xC2C1, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x0012, (g.sp & 0xFF) as u8); g.write8(0x0013, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.l; g.write8(g.hl(), v_t);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); let v_t = g.e; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); g.pc = g.hl(); return;
            }
            0x50C7 => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.e = v_t;
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.d; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4);
                g.tick(4); g.op_daa();
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x50D9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50D9;
                if g.should_yield() { return; }
                continue;
            }
            0x50D9 => {
                g.tick(4);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4);
                g.tick(12); g.write8(0xC2C0, (g.sp & 0xFF) as u8); g.write8(0xC2C1, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x0012, (g.sp & 0xFF) as u8); g.write8(0x0013, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.e = 0x2D;
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.d; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.l; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x0000);
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5137;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50F8;
                if g.should_yield() { return; }
                continue;
            }
            0x50F8 => {
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16);
                g.pc = 0x5338;
                if g.should_yield() { return; }
                continue;
            }
            0x5137 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(4); g.op_rlca();
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(12); g.write8(0xC2C0, (g.sp & 0xFF) as u8); g.write8(0xC2C1, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x0006, (g.sp & 0xFF) as u8); g.write8(0x0007, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12);
                g.pc = 0x5188;
                if g.should_yield() { return; }
                continue;
            }
            0x5188 => {
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.sp);
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); g.op_rrca();
                g.tick(8); g.a = g.read8(0xFFA6);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51C7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51A5;
                if g.should_yield() { return; }
                continue;
            }
            0x51A5 => {
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x51B0;
                if g.should_yield() { return; }
                continue;
            }
            0x51B0 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.h; g.alu_and(v_t);
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x51BE;
                if g.should_yield() { return; }
                continue;
            }
            0x51BE => {
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(12); g.write8(0x0026, (g.sp & 0xFF) as u8); g.write8(0x0027, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.pc = 0x51C7;
                if g.should_yield() { return; }
            }
            0x51C7 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.pc = 0x51CB;
                return;
            }
            0x5338 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(12); g.set_hl(0x0A57);
                g.tick(4); let v_t = g.d; g.l = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5346;
                if g.should_yield() { return; }
                continue;
            }
            0x5346 => {
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(12); g.write8(0x0016, (g.sp & 0xFF) as u8); g.write8(0x0017, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6677;
                    return;
                }
                g.tick(12);
                g.pc = 0x5356;
                if g.should_yield() { return; }
                continue;
            }
            0x5356 => {
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(4); let v_t = g.h; g.e = v_t;
                g.tick(12); g.set_de(0x0061);
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_t = g.b; g.c = v_t;
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5362;
                if g.should_yield() { return; }
                continue;
            }
            0x5362 => {
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(8); g.e = 0x41;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.d; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_xor(v_t);
                g.tick(4);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sbc(v_t);
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(8); g.push16(0x537C); g.pc = 0x0038; return;
            }
            0x537C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.push16(0x537E); g.pc = 0x0010; return;
            }
            0x537E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.b; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.push16(0x538C); g.pc = 0x0010; return;
            }
            0x538C => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4);
                g.tick(12); g.write8(0x43C0, (g.sp & 0xFF) as u8); g.write8(0x43C1, (g.sp >> 8) as u8);
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(4); g.op_rla();
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x53A8;
                if g.should_yield() { return; }
                continue;
            }
            0x53A8 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.l; g.alu_and(v_t);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.ime = true; g.ime_delay = 0; g.pc = g.pop16(); return;
            }
            0x569C => {
                g.tick(8); g.a = 0x0A;
                g.tick(12); g.set_hl(0xCEE9);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD071);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x0F);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56B8;
                    return;
                }
                g.tick(8);
                g.pc = 0x56AE;
                if g.should_yield() { return; }
                continue;
            }
            0x56AE => {
                g.tick(12); g.set_hl(0xCEE9);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x50);
                g.pc = 0x56B8;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0e_56b8(g: &mut Gb) {
    loop {
        match g.pc {
            0x56B8 => {
                g.tick(12); g.set_hl(0x581E);
                g.tick(12); g.a = g.read8(0xD030);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x56BF;
                if g.should_yield() { return; }
            }
            0x56BF => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56C8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56C2;
                if g.should_yield() { return; }
                continue;
            }
            0x56C2 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56C2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56C6;
                if g.should_yield() { return; }
                continue;
            }
            0x56C6 => {
                g.tick(12);
                g.pc = 0x56BF;
                if g.should_yield() { return; }
                continue;
            }
            0x56C8 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5722;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x56CD;
                if g.should_yield() { return; }
                continue;
            }
            0x56CD => {
                g.tick(8); g.push16(g.hl());
                g.pc = 0x56CE;
                if g.should_yield() { return; }
            }
            0x56CE => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56E5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56D3;
                if g.should_yield() { return; }
                continue;
            }
            0x56D3 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x5726);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.set_de(0x56CE);
                g.tick(8); g.push16(g.de());
                g.tick(4); g.pc = g.hl(); return;
            }
            0x56E5 => {
                g.tick(12); g.set_hl(0xCEE9);
                g.tick(12); g.set_de(0xCFEC);
                g.tick(8); g.c = 0x04;
                g.pc = 0x56ED;
                if g.should_yield() { return; }
            }
            0x56ED => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56E5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56F2;
                if g.should_yield() { return; }
                continue;
            }
            0x56F2 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56FB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56F5;
                if g.should_yield() { return; }
                continue;
            }
            0x56F5 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56E5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56F9;
                if g.should_yield() { return; }
                continue;
            }
            0x56F9 => {
                g.tick(12);
                g.pc = 0x56ED;
                if g.should_yield() { return; }
                continue;
            }
            0x56FB => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.pc = 0x56FC;
                if g.should_yield() { return; }
            }
            0x56FC => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_cp(0x05);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56FC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5703;
                if g.should_yield() { return; }
                continue;
            }
            0x5703 => {
                g.tick(12); g.set_hl(0xCEE9);
                g.tick(12); g.set_de(0xCFEC);
                g.tick(8); g.c = 0x04;
                g.pc = 0x570B;
                if g.should_yield() { return; }
            }
            0x570B => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5710;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x570F;
                if g.should_yield() { return; }
                continue;
            }
            0x570F => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x5710;
                if g.should_yield() { return; }
            }
            0x5710 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5718;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5714;
                if g.should_yield() { return; }
                continue;
            }
            0x5714 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12);
                g.pc = 0x571A;
                if g.should_yield() { return; }
                continue;
            }
            0x5718 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.pc = 0x571A;
                if g.should_yield() { return; }
            }
            0x571A => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x570B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x571E;
                if g.should_yield() { return; }
                continue;
            }
            0x571E => {
                g.tick(12); g.set_hl(0xCEE9);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5722 => {
                g.tick(12); g.set_hl(0xCFEC);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x572E => {
                g.tick(12); g.a = g.read8(0xD017);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5733;
                if g.should_yield() { return; }
                continue;
            }
            0x5733 => {
                g.tick(12); g.set_hl(0xCEE8);
                g.tick(12); g.set_de(0xCFEC);
                g.tick(8); g.b = 0x05;
                g.pc = 0x573B;
                if g.should_yield() { return; }
            }
            0x573B => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x573D;
                if g.should_yield() { return; }
                continue;
            }
            0x573D => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5741;
                if g.should_yield() { return; }
                continue;
            }
            0x5741 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(16); g.push16(0x5745); g.pc = 0x5807; return;
            }
            0x5745 => {
                g.tick(12); g.a = g.read8(0xCFCD);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x573B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x574B;
                if g.should_yield() { return; }
                continue;
            }
            0x574B => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0x5765);
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x575A); g.pc = 0x3DA7; return;
            }
            0x575A => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x573B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x575F;
                if g.should_yield() { return; }
                continue;
            }
            0x575F => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_add(0x05);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x573B;
                if g.should_yield() { return; }
                continue;
            }
            0x576A => {
                g.tick(12); g.a = g.read8(0xCCD5);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5770;
                if g.should_yield() { return; }
                continue;
            }
            0x5770 => {
                g.tick(12); g.set_hl(0xCEE8);
                g.tick(12); g.set_de(0xCFEC);
                g.tick(8); g.b = 0x05;
                g.pc = 0x5778;
                if g.should_yield() { return; }
            }
            0x5778 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x577A;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0e_577a(g: &mut Gb) {
    loop {
        match g.pc {
            0x577A => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x577E;
                if g.should_yield() { return; }
                continue;
            }
            0x577E => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(16); g.push16(0x5782); g.pc = 0x5807; return;
            }
            0x5782 => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.tick(8); g.alu_cp(0x0A);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5778;
                    return;
                }
                g.tick(8);
                g.pc = 0x5789;
                if g.should_yield() { return; }
                continue;
            }
            0x5789 => {
                g.tick(8); g.alu_cp(0x1A);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5797;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x578D;
                if g.should_yield() { return; }
                continue;
            }
            0x578D => {
                g.tick(8); g.alu_cp(0x32);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5778;
                    return;
                }
                g.tick(8);
                g.pc = 0x5791;
                if g.should_yield() { return; }
                continue;
            }
            0x5791 => {
                g.tick(8); g.alu_cp(0x42);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5797;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5795;
                if g.should_yield() { return; }
                continue;
            }
            0x5795 => {
                g.tick(12);
                g.pc = 0x5778;
                return;
            }
            0x5797 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(12);
                g.pc = 0x5778;
                return;
            }
            0x579A => {
                g.tick(12); g.set_hl(0xCEE8);
                g.tick(12); g.set_de(0xCFEC);
                g.tick(8); g.b = 0x05;
                g.pc = 0x57A2;
                if g.should_yield() { return; }
            }
            0x57A2 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x57A4;
                if g.should_yield() { return; }
                continue;
            }
            0x57A4 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x57A8;
                if g.should_yield() { return; }
                continue;
            }
            0x57A8 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(16); g.push16(0x57AC); g.pc = 0x5807; return;
            }
            0x57AC => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0x65BB);
                g.tick(8); g.b = 0x0F;
                g.tick(16); g.push16(0x57B7); g.pc = 0x3E84; return;
            }
            0x57B7 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.alu_cp(0x10);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57A2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57C1;
                if g.should_yield() { return; }
                continue;
            }
            0x57C1 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x57C6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57C3;
                if g.should_yield() { return; }
                continue;
            }
            0x57C3 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(12);
                g.pc = 0x57A2;
                if g.should_yield() { return; }
                continue;
            }
            0x57C6 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xCFCE);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_hl(0xCFEC);
                g.tick(8); g.b = 0x05;
                g.tick(8); g.c = 0x00;
                g.pc = 0x57D4;
                if g.should_yield() { return; }
            }
            0x57D4 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57FC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57D7;
                if g.should_yield() { return; }
                continue;
            }
            0x57D7 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57FC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57DB;
                if g.should_yield() { return; }
                continue;
            }
            0x57DB => {
                g.tick(16); g.push16(0x57DE); g.pc = 0x5807; return;
            }
            0x57DE => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.tick(8); g.alu_cp(0x28);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57FB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57E5;
                if g.should_yield() { return; }
                continue;
            }
            0x57E5 => {
                g.tick(8); g.alu_cp(0x29);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57FB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57E9;
                if g.should_yield() { return; }
                continue;
            }
            0x57E9 => {
                g.tick(8); g.alu_cp(0x2B);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57FB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57ED;
                if g.should_yield() { return; }
                continue;
            }
            0x57ED => {
                g.tick(12); g.a = g.read8(0xCFCE);
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57D4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57F3;
                if g.should_yield() { return; }
                continue;
            }
            0x57F3 => {
                g.tick(12); g.a = g.read8(0xCFCD);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57FB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57F9;
                if g.should_yield() { return; }
                continue;
            }
            0x57F9 => {
                g.tick(12);
                g.pc = 0x57D4;
                if g.should_yield() { return; }
                continue;
            }
            0x57FB => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x57FC;
                if g.should_yield() { return; }
            }
            0x57FC => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57A2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5803;
                if g.should_yield() { return; }
                continue;
            }
            0x5803 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(12);
                g.pc = 0x57A2;
                if g.should_yield() { return; }
                continue;
            }
            0x5806 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5807 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0x4000);
                g.tick(12); g.set_bc(0x0006);
                g.tick(16); g.push16(0x5814); g.pc = 0x3A74; return;
            }
            0x5814 => {
                g.tick(12); g.set_de(0xCFCB);
                g.tick(16); g.push16(0x581A); g.pc = 0x00B1; return;
            }
            0x581A => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B06 => {
                g.tick(12); g.set_hl(0xD0DB);
                g.tick(12); g.set_de(0xD0E0);
                g.tick(8); g.b = 0x00;
                g.pc = 0x5B0E;
                if g.should_yield() { return; }
            }
            0x5B0E => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B40;
                    return;
                }
                g.tick(8);
                g.pc = 0x5B12;
                if g.should_yield() { return; }
                continue;
            }
            0x5B12 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(8); g.a = 0x2F;
                g.tick(12); g.write8(0xD0B6, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD0B5, g.a);
                g.tick(16); g.push16(0x5B23); g.pc = 0x3762; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

