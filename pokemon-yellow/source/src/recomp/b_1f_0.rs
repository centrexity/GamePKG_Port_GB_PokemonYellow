// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x1F (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_1f_41cc(g: &mut Gb) {
    loop {
        match g.pc {
            0x41CC => {
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.e; g.alu_or(v_t);
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.alu_add(0x44);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12); let v_w = g.alu_add_sp(0x44); g.set_hl(v_w);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4228;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41E3;
                if g.should_yield() { return; }
                continue;
            }
            0x41E3 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_xor(v_t);
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); g.op_rlca();
                if g.flag_z() {
                    g.tick(16); g.push16(0x41FC); g.pc = 0x4445; return;
                }
                g.tick(12);
                g.pc = 0x41FC;
                if g.should_yield() { return; }
                continue;
            }
            0x41FC => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.l; g.h = v_t;
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.l; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.a; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_and(v_t);
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.h; g.alu_cp(v_t);
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8);
                let v_t = g.e; g.cb_bit(0, v_t);
                g.tick(4); g.op_rlca();
                g.tick(8); g.alu_sub(0x43);
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(8); g.sp = g.hl();
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); g.do_stop(); g.pc = 0x4228; return;
            }
            0x4228 => {
                g.tick(4); g.op_rlca();
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.a; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.d; g.alu_xor(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4248;
                if g.should_yield() { return; }
                continue;
            }
            0x4248 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x424A;
                if g.should_yield() { return; }
                continue;
            }
            0x424A => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4);
                g.tick(12); g.set_bc(0x5BDA);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_t = g.l; g.alu_and(v_t);
                g.tick(4); let v_t = g.h; g.e = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(12); g.set_bc(0x73C1);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); let v_t = g.l; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(12); g.set_de(0x0172);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_t = g.l; g.h = v_t;
                g.tick(12); g.set_bc(0x6567);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_t = g.h; g.alu_or(v_t);
                g.tick(4); let v_t = g.l; g.h = v_t;
                g.tick(4);
                g.tick(8); g.push16(0x4272); g.pc = 0x0018; return;
            }
            0x4272 => {
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(12); g.set_bc(0x71FC);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4277;
                if g.should_yield() { return; }
                continue;
            }
            0x4277 => {
                g.tick(12); g.set_hl(0x0152);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x0252;
                    return;
                }
                g.tick(12);
                g.pc = 0x427D;
                if g.should_yield() { return; }
                continue;
            }
            0x427D => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.e; g.d = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.alu_adc(0x54);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(12); g.set_bc(0x70FE);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_t = g.h; g.e = v_t;
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(12); g.set_bc(0x5941);
                g.tick(4); g.write8(g.bc(), g.a);
                g.pc = 0x4292;
                return;
            }
            0x4445 => {
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); g.ime = false; g.ime_delay = 0;
                g.tick(4);
                g.tick(8); g.b = 0x10;
                g.tick(12); g.write8(0xECFF, (g.sp & 0xFF) as u8); g.write8(0xED00, (g.sp >> 8) as u8);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); g.do_stop(); g.pc = 0x4451; return;
            }
            0x4451 => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); g.a = g.read8(0xFF00 | (g.c as u16));
                g.tick(4);
                g.tick(8); g.b = 0x24;
                g.tick(4); g.a = g.read8(0xFF00 | (g.c as u16));
                g.tick(4);
                g.tick(8); g.b = 0x10;
                g.tick(4); g.op_rla();
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); g.a = g.read8(0xFF00 | (g.c as u16));
                g.tick(4);
                g.tick(8); g.b = 0x10;
                g.tick(12); g.write8(0xECFF, (g.sp & 0xFF) as u8); g.write8(0xED00, (g.sp >> 8) as u8);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); g.do_stop(); g.pc = 0x4466; return;
            }
            0x4466 => {
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(8); g.a = g.read8(0xFFF0);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); g.a = g.read8(0xFF00 | (g.c as u16));
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(8); g.b = 0x10;
                g.tick(12); g.write8(0xECFF, (g.sp & 0xFF) as u8); g.write8(0xED00, (g.sp >> 8) as u8);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); g.a = g.read8(0xFF00 | (g.c as u16));
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4476;
                if g.should_yield() { return; }
                continue;
            }
            0x4476 => {
                g.tick(4); g.op_rlca();
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); g.op_rlca();
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); g.op_rlca();
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); g.op_rlca();
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); g.op_rlca();
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); g.op_rlca();
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); g.op_rlca();
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x449A;
                if g.should_yield() { return; }
                continue;
            }
            0x449A => {
                g.tick(4); g.op_rlca();
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); g.op_rlca();
                g.tick(8); g.push16(0x44A0); g.pc = 0x0038; return;
            }
            0x50D6 => {
                g.tick(8); g.a = g.read8(0xFFDC);
                g.tick(8); g.c = 0x00;
                g.tick(12); g.set_hl(0x5106);
                g.pc = 0x50DD;
                if g.should_yield() { return; }
            }
            0x50DD => {
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x50E4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50E0;
                if g.should_yield() { return; }
                continue;
            }
            0x50E0 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x50DD;
                if g.should_yield() { return; }
                continue;
            }
            0x50E4 => {
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x50E8); g.pc = 0x2233; return;
            }
            0x50E8 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x50F8);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(16); g.push16(0x50F5); g.pc = 0x2211; return;
            }
            0x50F5 => {
                g.tick(16);
                g.pc = 0x216B;
                return;
            }
            0x510D => {
                g.tick(12); g.write8(0xC001, g.a);
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x518E;
                    return;
                }
                g.tick(12);
                g.pc = 0x5118;
                if g.should_yield() { return; }
                continue;
            }
            0x5118 => {
                g.tick(8); g.alu_cp(0xC2);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x512D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x511D;
                if g.should_yield() { return; }
                continue;
            }
            0x511D => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x512D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5120;
                if g.should_yield() { return; }
                continue;
            }
            0x5120 => {
                g.tick(8); g.alu_cp(0xFD);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5127;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5124;
                if g.should_yield() { return; }
                continue;
            }
            0x5124 => {
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x512D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5127;
                if g.should_yield() { return; }
                continue;
            }
            0x5127 => {
                g.tick(16); g.push16(0x512A); g.pc = 0x22AA; return;
            }
            0x512A => {
                g.tick(16);
                g.pc = 0x5192;
                return;
            }
            0x512D => {
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.h = 0x00;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12); g.set_de(0x4000);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xC0EC, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xC0ED, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0xC0);
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x5146;
                if g.should_yield() { return; }
            }
            0x5146 => {
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.a = g.read8(0xC0EC);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.a = g.read8(0xC0ED);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0xC026);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5182;
                    return;
                }
                g.tick(8);
                g.pc = 0x5165;
                if g.should_yield() { return; }
                continue;
            }
            0x5165 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.alu_cp(0x07);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5179;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x516A;
                if g.should_yield() { return; }
                continue;
            }
            0x516A => {
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(8); g.alu_cp(0x14);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5172;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5171;
                if g.should_yield() { return; }
                continue;
            }
            0x5171 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5172 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x14);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5182;
                    return;
                }
                g.tick(8);
                g.pc = 0x5177;
                if g.should_yield() { return; }
                continue;
            }
            0x5177 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5182;
                    return;
                }
                g.tick(8);
                g.pc = 0x5179;
                if g.should_yield() { return; }
                continue;
            }
            0x5179 => {
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5182;
                    return;
                }
                g.tick(8);
                g.pc = 0x517F;
                if g.should_yield() { return; }
                continue;
            }
            0x517F => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5182;
                    return;
                }
                g.tick(8);
                g.pc = 0x5181;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1f_5181(g: &mut Gb) {
    loop {
        match g.pc {
            0x5181 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5182 => {
                g.tick(16); g.push16(0x5185); g.pc = 0x22C0; return;
            }
            0x5185 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5192;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x518A;
                if g.should_yield() { return; }
                continue;
            }
            0x518A => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(16);
                g.pc = 0x5146;
                return;
            }
            0x518E => {
                g.tick(16); g.push16(0x5191); g.pc = 0x22D6; return;
            }
            0x5191 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5192 => {
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.h = 0x00;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12); g.set_de(0x4000);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(12); g.set_hl(0xC006);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.c = 0x00;
                g.pc = 0x51B4;
                if g.should_yield() { return; }
            }
            0x51B4 => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51BC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51B7;
                if g.should_yield() { return; }
                continue;
            }
            0x51B7 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x51B4;
                if g.should_yield() { return; }
                continue;
            }
            0x51BC => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_cp(0x03);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x51CC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51C6;
                if g.should_yield() { return; }
                continue;
            }
            0x51C6 => {
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.pc = 0x51CC;
                if g.should_yield() { return; }
            }
            0x51CC => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0xC026);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51B4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51EC;
                if g.should_yield() { return; }
                continue;
            }
            0x51EC => {
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(8); g.alu_cp(0x14);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x51F5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51F3;
                if g.should_yield() { return; }
                continue;
            }
            0x51F3 => {
                g.tick(12);
                g.pc = 0x521F;
                if g.should_yield() { return; }
                continue;
            }
            0x51F5 => {
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(8); g.alu_cp(0x86);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x521F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51FC;
                if g.should_yield() { return; }
                continue;
            }
            0x51FC => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5200;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51FE;
                if g.should_yield() { return; }
                continue;
            }
            0x51FE => {
                g.tick(12);
                g.pc = 0x521F;
                if g.should_yield() { return; }
                continue;
            }
            0x5200 => {
                g.tick(12); g.set_hl(0xC02A);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC012);
                g.tick(12); g.set_de(0x5220);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xC005);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x521F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5216;
                if g.should_yield() { return; }
                continue;
            }
            0x5216 => {
                g.tick(8); g.a = g.read8(0xFF24);
                g.tick(12); g.write8(0xC005, g.a);
                g.tick(8); g.a = 0x77;
                g.tick(8); g.write8(0xFF24, g.a);
                g.pc = 0x521F;
                if g.should_yield() { return; }
            }
            0x521F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

