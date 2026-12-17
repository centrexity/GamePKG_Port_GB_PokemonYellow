// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x03 (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_03_4000(g: &mut Gb) {
    loop {
        match g.pc {
            0x4000 => {
                g.tick(8); g.a = g.read8(0xFFF8);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4004;
                if g.should_yield() { return; }
                continue;
            }
            0x4004 => {
                g.tick(8); g.a = 0x20;
                g.tick(8); g.write8(0xFF00, g.a);
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(8); g.alu_and(0x0F);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0x10;
                g.tick(8); g.write8(0xFF00, g.a);
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(8); g.write8(0xFFF5, g.a);
                g.tick(8); g.a = 0x30;
                g.tick(8); g.write8(0xFF00, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x402D => {
                g.tick(8); g.a = g.read8(0xFFF5);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_and(0x4F);
                g.tick(8); g.alu_cp(0x0F);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x406B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4037;
                if g.should_yield() { return; }
                continue;
            }
            0x4037 => {
                g.tick(8); g.a = g.read8(0xFFB1);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.b; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.e; g.alu_and(v_t);
                g.tick(8); g.write8(0xFFB2, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(8); g.write8(0xFFB3, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.write8(0xFFB1, g.a);
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4063;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x404D;
                if g.should_yield() { return; }
                continue;
            }
            0x404D => {
                g.tick(8); g.a = g.read8(0xFFB1);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(12); g.a = g.read8(0xCD6B);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4056;
                if g.should_yield() { return; }
                continue;
            }
            0x4056 => {
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = g.read8(0xFFB3);
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(8); g.write8(0xFFB3, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4063 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.write8(0xFFB3, g.a);
                g.tick(8); g.write8(0xFFB2, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x406B => {
                g.tick(16); g.push16(0x406E); g.pc = 0x1E64; return;
            }
            0x406E => {
                g.tick(8); g.a = 0x30;
                g.tick(8); g.write8(0xFF00, g.a);
                g.tick(12); g.set_hl(0xFF8A);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x1D05;
                    return;
                }
                g.tick(12);
                g.pc = 0x4079;
                if g.should_yield() { return; }
                continue;
            }
            0x4079 => {
                g.tick(16);
                g.pc = 0x01B9;
                return;
            }
            0x407C => {
                g.tick(8); g.a = 0x90;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(8); g.write8(0xFF4A, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.write8(0xD13A, g.a);
                g.tick(12); g.write8(0xD05B, g.a);
                g.tick(8); g.write8(0xFFB3, g.a);
                g.tick(8); g.write8(0xFFB2, g.a);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(12); g.write8(0xD5A2, g.a);
                g.tick(12); g.set_hl(0xD73E);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(12); g.set_bc(0x001E);
                g.tick(16); g.push16(0x40A5); g.pc = 0x166E; return;
            }
            0x40A5 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x40A6 => {
                g.tick(12); g.a = g.read8(0xD3AD);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x40AB;
                if g.should_yield() { return; }
                continue;
            }
            0x40AB => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0xD3AE);
                g.pc = 0x40AF;
                if g.should_yield() { return; }
            }
            0x40AF => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40CA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40B5;
                if g.should_yield() { return; }
                continue;
            }
            0x40B5 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40CB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40BC;
                if g.should_yield() { return; }
                continue;
            }
            0x40BC => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD42E, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(12); g.set_hl(0xD735);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x40CA => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x40CB;
                if g.should_yield() { return; }
            }
            0x40CB => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40AF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40D1;
                if g.should_yield() { return; }
                continue;
            }
            0x40D1 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x40D2 => {
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x40D8;
                if g.should_yield() { return; }
                continue;
            }
            0x40D8 => {
                g.tick(12); g.set_hl(0x412F);
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.pc = 0x40E7;
                if g.should_yield() { return; }
            }
            0x40E7 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x40EB;
                if g.should_yield() { return; }
                continue;
            }
            0x40EB => {
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x411F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40EE;
                if g.should_yield() { return; }
                continue;
            }
            0x40EE => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4120;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40F2;
                if g.should_yield() { return; }
                continue;
            }
            0x40F2 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40E7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40F6;
                if g.should_yield() { return; }
                continue;
            }
            0x40F6 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0xA1);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD665, g.a);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4123;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4102;
                if g.should_yield() { return; }
                continue;
            }
            0x4102 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0xA2);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD667, g.a);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4123;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x410E;
                if g.should_yield() { return; }
                continue;
            }
            0x410E => {
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD6FF, g.a);
                g.tick(12); g.write8(0xD119, g.a);
                g.tick(16); g.push16(0x411E); g.pc = 0x0FD6; return;
            }
            0x411E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x411F => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x4120;
                if g.should_yield() { return; }
            }
            0x4120 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x40E7;
                if g.should_yield() { return; }
                continue;
            }
            0x4123 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD6FF, g.a);
                g.tick(12); g.write8(0xD119, g.a);
                g.tick(16); g.push16(0x412E); g.pc = 0x0FD6; return;
            }
            0x412E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4148 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x416B);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_de(0x4167);
                g.tick(8); g.push16(g.de());
                g.tick(4); g.pc = g.hl(); return;
            }
            0x4167 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_4173(g: &mut Gb) {
    loop {
        match g.pc {
            0x4173 => {
                g.tick(12); g.a = g.read8(0xD367);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4195;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x417B;
                if g.should_yield() { return; }
                continue;
            }
            0x417B => {
                g.tick(12);
                g.pc = 0x4193;
                if g.should_yield() { return; }
                continue;
            }
            0x417D => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4195;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4181;
                if g.should_yield() { return; }
                continue;
            }
            0x4181 => {
                g.tick(12);
                g.pc = 0x4193;
                if g.should_yield() { return; }
                continue;
            }
            0x4183 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4195;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4187;
                if g.should_yield() { return; }
                continue;
            }
            0x4187 => {
                g.tick(12);
                g.pc = 0x4193;
                if g.should_yield() { return; }
                continue;
            }
            0x4189 => {
                g.tick(12); g.a = g.read8(0xD368);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4195;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4191;
                if g.should_yield() { return; }
                continue;
            }
            0x4191 => {
                g.tick(12);
                g.pc = 0x4193;
                if g.should_yield() { return; }
                continue;
            }
            0x4193 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4195 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4197 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x419D); g.pc = 0x42D4; return;
            }
            0x419D => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x63);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41D9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41A4;
                if g.should_yield() { return; }
                continue;
            }
            0x41A4 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x41C0);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xCFC5);
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x41BC); g.pc = 0x3DA7; return;
            }
            0x41BC => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x41D9 => {
                g.tick(12); g.a = g.read8(0xCFC5);
                g.tick(8); g.alu_cp(0x15);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41E3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41E0;
                if g.should_yield() { return; }
                continue;
            }
            0x41E0 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(12);
                g.pc = 0x41BC;
                if g.should_yield() { return; }
                continue;
            }
            0x41E3 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12);
                g.pc = 0x41BC;
                if g.should_yield() { return; }
                continue;
            }
            0x41E6 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.b = 0x06;
                g.tick(12); g.set_hl(0x6785);
                g.tick(16); g.push16(0x41F1); g.pc = 0x3E84; return;
            }
            0x41F1 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4211;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41F3;
                if g.should_yield() { return; }
                continue;
            }
            0x41F3 => {
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x4215);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.set_de(0x0001);
                g.tick(12); g.a = g.read8(0xC45C);
                g.tick(16); g.push16(0x420A); g.pc = 0x3DA7; return;
            }
            0x420A => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4211;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x420C;
                if g.should_yield() { return; }
                continue;
            }
            0x420C => {
                g.tick(12); g.set_hl(0xD735);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFB; g.write8(g.hl(), v_t);
                g.pc = 0x4211;
                if g.should_yield() { return; }
            }
            0x4211 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x427B => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0xD9);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4281;
                if g.should_yield() { return; }
                continue;
            }
            0x4281 => {
                g.tick(8); g.alu_cp(0xE2);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4284;
                if g.should_yield() { return; }
                continue;
            }
            0x4284 => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x0307);
                g.tick(16); g.push16(0x428D); g.pc = 0x16F0; return;
            }
            0x428D => {
                g.tick(12); g.set_hl(0xC3B5);
                g.tick(12); g.set_de(0xD70C);
                g.tick(12); g.set_bc(0x0203);
                g.tick(16); g.push16(0x4299); g.pc = 0x3C5B; return;
            }
            0x4299 => {
                g.tick(12); g.set_hl(0xC3B8);
                g.tick(12); g.set_de(0x42C4);
                g.tick(16); g.push16(0x42A2); g.pc = 0x1723; return;
            }
            0x42A2 => {
                g.tick(12); g.set_hl(0xC3DD);
                g.tick(12); g.set_de(0x42C9);
                g.tick(16); g.push16(0x42AB); g.pc = 0x1723; return;
            }
            0x42AB => {
                g.tick(12); g.a = g.read8(0xDA46);
                g.tick(8); g.alu_cp(0x0A);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x42B8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42B2;
                if g.should_yield() { return; }
                continue;
            }
            0x42B2 => {
                g.tick(12); g.set_hl(0xC3E1);
                g.tick(8); g.a = 0x7F;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x42B8;
                if g.should_yield() { return; }
            }
            0x42B8 => {
                g.tick(12); g.set_hl(0xC3E2);
                g.tick(12); g.set_de(0xDA46);
                g.tick(12); g.set_bc(0x0102);
                g.tick(16);
                g.pc = 0x3C5B;
                return;
            }
            0x42D1 => {
                g.tick(16); g.push16(0x42D4); g.pc = 0x3ED7; return;
            }
            0x42D4 => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42E8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42E2;
                if g.should_yield() { return; }
                continue;
            }
            0x42E2 => {
                g.tick(12); g.a = g.read8(0xC484);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12);
                g.pc = 0x4304;
                return;
            }
            0x42E8 => {
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42F2;
                    return;
                }
                g.tick(8);
                g.pc = 0x42EC;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_42ec(g: &mut Gb) {
    loop {
        match g.pc {
            0x42EC => {
                g.tick(12); g.a = g.read8(0xC434);
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(12);
                g.pc = 0x4304;
                if g.should_yield() { return; }
                continue;
            }
            0x42F2 => {
                g.tick(8); g.alu_cp(0x08);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42FC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42F6;
                if g.should_yield() { return; }
                continue;
            }
            0x42F6 => {
                g.tick(12); g.a = g.read8(0xC45A);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(12);
                g.pc = 0x4304;
                if g.should_yield() { return; }
                continue;
            }
            0x42FC => {
                g.tick(8); g.alu_cp(0x0C);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4304;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4300;
                if g.should_yield() { return; }
                continue;
            }
            0x4300 => {
                g.tick(12); g.a = g.read8(0xC45E);
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.pc = 0x4304;
                if g.should_yield() { return; }
            }
            0x4304 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.write8(0xCFC5, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4309 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(12); g.set_hl(0xD360);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4323;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4318;
                if g.should_yield() { return; }
                continue;
            }
            0x4318 => {
                g.tick(12); g.set_hl(0xFFDB);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xC4AC);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12);
                g.pc = 0x434E;
                if g.should_yield() { return; }
                continue;
            }
            0x4323 => {
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4332;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4327;
                if g.should_yield() { return; }
                continue;
            }
            0x4327 => {
                g.tick(12); g.set_hl(0xFFDB);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xC40C);
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(12);
                g.pc = 0x434E;
                if g.should_yield() { return; }
                continue;
            }
            0x4332 => {
                g.tick(8); g.alu_cp(0x08);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4341;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4336;
                if g.should_yield() { return; }
                continue;
            }
            0x4336 => {
                g.tick(12); g.set_hl(0xFFDB);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xC458);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(12);
                g.pc = 0x434E;
                if g.should_yield() { return; }
                continue;
            }
            0x4341 => {
                g.tick(8); g.alu_cp(0x0C);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x434E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4345;
                if g.should_yield() { return; }
                continue;
            }
            0x4345 => {
                g.tick(12); g.set_hl(0xFFDB);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xC460);
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.pc = 0x434E;
                if g.should_yield() { return; }
            }
            0x434E => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.write8(0xD71B, g.a);
                g.tick(12); g.write8(0xCFC5, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4356 => {
                g.tick(16); g.push16(0x4359); g.pc = 0x4309; return;
            }
            0x4359 => {
                g.tick(16); g.push16(0x435C); g.pc = 0x15C3; return;
            }
            0x435C => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4374;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x435E;
                if g.should_yield() { return; }
                continue;
            }
            0x435E => {
                g.tick(12); g.set_hl(0x0ADA);
                g.tick(16); g.push16(0x4364); g.pc = 0x0AA0; return;
            }
            0x4364 => {
                g.tick(8); g.a = 0xFF;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4374;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4368;
                if g.should_yield() { return; }
                continue;
            }
            0x4368 => {
                g.tick(12); g.a = g.read8(0xD71B);
                g.tick(8); g.alu_cp(0x15);
                g.tick(8); g.a = 0xFF;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4374;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4371;
                if g.should_yield() { return; }
                continue;
            }
            0x4371 => {
                g.tick(16); g.push16(0x4374); g.pc = 0x4378; return;
            }
            0x4374 => {
                g.tick(12); g.write8(0xD71B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4378 => {
                g.tick(12); g.a = g.read8(0xD717);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0xC214);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFFDC, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFFDD, g.a);
                g.tick(12); g.a = g.read8(0xD4E0);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_de(0x000F);
                g.tick(12); g.set_hl(0xC214);
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(8); g.alu_and(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x43BA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x439B;
                if g.should_yield() { return; }
                continue;
            }
            0x439B => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFFDD);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x43B4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x43A1;
                if g.should_yield() { return; }
                continue;
            }
            0x43A1 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(4); g.op_rrca();
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x43AE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x43A9;
                if g.should_yield() { return; }
                continue;
            }
            0x43A9 => {
                g.tick(8); g.a = g.read8(0xFFDC);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12);
                g.pc = 0x43B1;
                if g.should_yield() { return; }
                continue;
            }
            0x43AE => {
                g.tick(8); g.a = g.read8(0xFFDC);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x43B1;
                if g.should_yield() { return; }
            }
            0x43B1 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x43D9;
                    return;
                }
                g.tick(8);
                g.pc = 0x43B4;
                if g.should_yield() { return; }
                continue;
            }
            0x43B4 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x43DC;
                    return;
                }
                g.tick(8);
                g.pc = 0x43B7;
                if g.should_yield() { return; }
                continue;
            }
            0x43B7 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12);
                g.pc = 0x439B;
                if g.should_yield() { return; }
                continue;
            }
            0x43BA => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFDC);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x43D3;
                    return;
                }
                g.tick(8);
                g.pc = 0x43C1;
                if g.should_yield() { return; }
                continue;
            }
            0x43C1 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x43CD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x43C8;
                if g.should_yield() { return; }
                continue;
            }
            0x43C8 => {
                g.tick(8); g.a = g.read8(0xFFDD);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12);
                g.pc = 0x43D0;
                if g.should_yield() { return; }
                continue;
            }
            0x43CD => {
                g.tick(8); g.a = g.read8(0xFFDD);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.pc = 0x43D0;
                if g.should_yield() { return; }
            }
            0x43D0 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x43D9;
                    return;
                }
                g.tick(8);
                g.pc = 0x43D3;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_43d3(g: &mut Gb) {
    loop {
        match g.pc {
            0x43D3 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x43DC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x43D6;
                if g.should_yield() { return; }
                continue;
            }
            0x43D6 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12);
                g.pc = 0x43BA;
                return;
            }
            0x43D9 => {
                g.tick(8); g.a = 0xFF;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x43DC => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x43DE => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x44C2;
                    return;
                }
                g.tick(12);
                g.pc = 0x43E5;
                if g.should_yield() { return; }
                continue;
            }
            0x43E5 => {
                g.tick(12); g.a = g.read8(0xD492);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x44C2;
                    return;
                }
                g.tick(12);
                g.pc = 0x43ED;
                if g.should_yield() { return; }
                continue;
            }
            0x43ED => {
                g.tick(12); g.a = g.read8(0xD72D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x44C2;
                    return;
                }
                g.tick(12);
                g.pc = 0x43F5;
                if g.should_yield() { return; }
                continue;
            }
            0x43F5 => {
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x44C2;
                    return;
                }
                g.tick(12);
                g.pc = 0x43FC;
                if g.should_yield() { return; }
                continue;
            }
            0x43FC => {
                g.tick(16); g.push16(0x43FF); g.pc = 0x4684; return;
            }
            0x43FF => {
                g.tick(16); g.push16(0x4402); g.pc = 0x44C7; return;
            }
            0x4402 => {
                g.tick(12); g.a = g.read8(0xD13A);
                g.tick(8); g.alu_and(0x03);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x44A6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x440A;
                if g.should_yield() { return; }
                continue;
            }
            0x440A => {
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0xD16E);
                g.tick(12); g.set_de(0xD163);
                g.pc = 0x4413;
                if g.should_yield() { return; }
            }
            0x4413 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x08);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4470;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4418;
                if g.should_yield() { return; }
                continue;
            }
            0x4418 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x446E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4420;
                if g.should_yield() { return; }
                continue;
            }
            0x4420 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x442A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4426;
                if g.should_yield() { return; }
                continue;
            }
            0x4426 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x446E;
                if g.should_yield() { return; }
                continue;
            }
            0x442A => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x446E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x442E;
                if g.should_yield() { return; }
                continue;
            }
            0x442E => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.push16(g.de());
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(16); g.push16(0x4440); g.pc = 0x139A; return;
            }
            0x4440 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(16); g.push16(0x4447); g.pc = 0x3C29; return;
            }
            0x4447 => {
                g.tick(8); g.a = 0xD0;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x444E); g.pc = 0x2817; return;
            }
            0x444E => {
                g.tick(12); g.set_hl(0x4E18);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x4456); g.pc = 0x3E84; return;
            }
            0x4456 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x446C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4458;
                if g.should_yield() { return; }
                continue;
            }
            0x4458 => {
                g.tick(8); g.e = 0x03;
                g.tick(12); g.set_hl(0x4000);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x4462); g.pc = 0x3E84; return;
            }
            0x4462 => {
                g.tick(12); g.set_hl(0x430A);
                g.tick(8); g.d = 0x09;
                g.tick(8); g.b = 0x3D;
                g.tick(16); g.push16(0x446C); g.pc = 0x3E84; return;
            }
            0x446C => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x446E;
                if g.should_yield() { return; }
            }
            0x446E => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x4470;
                if g.should_yield() { return; }
            }
            0x4470 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4481;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4475;
                if g.should_yield() { return; }
                continue;
            }
            0x4475 => {
                g.tick(12); g.set_bc(0x002C);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCF91);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x4413;
                if g.should_yield() { return; }
                continue;
            }
            0x4481 => {
                g.tick(12); g.set_hl(0xD16E);
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.e = 0x00;
                g.pc = 0x448A;
                if g.should_yield() { return; }
            }
            0x448A => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x08);
                g.tick(4); let v_t = g.e; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_bc(0x002C);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x448A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4496;
                if g.should_yield() { return; }
                continue;
            }
            0x4496 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x44A6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x449A;
                if g.should_yield() { return; }
                continue;
            }
            0x449A => {
                g.tick(8); g.b = 0x02;
                g.tick(8); g.a = 0x1F;
                g.tick(16); g.push16(0x44A1); g.pc = 0x3EB4; return;
            }
            0x44A1 => {
                g.tick(8); g.a = 0x97;
                g.tick(16); g.push16(0x44A6); g.pc = 0x2238; return;
            }
            0x44A6 => {
                g.tick(8); g.a = 0x14;
                g.tick(16); g.push16(0x44AB); g.pc = 0x3EB4; return;
            }
            0x44AB => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x44C2;
                    return;
                }
                g.tick(8);
                g.pc = 0x44AF;
                if g.should_yield() { return; }
                continue;
            }
            0x44AF => {
                g.tick(16); g.push16(0x44B2); g.pc = 0x3C29; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_44b2(g: &mut Gb) {
    loop {
        match g.pc {
            0x44B2 => {
                g.tick(8); g.a = 0xD1;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x44B9); g.pc = 0x2817; return;
            }
            0x44B9 => {
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xFF;
                g.tick(12);
                g.pc = 0x44C3;
                if g.should_yield() { return; }
                continue;
            }
            0x44C2 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x44C3;
                if g.should_yield() { return; }
            }
            0x44C3 => {
                g.tick(12); g.write8(0xD12C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x44C7 => {
                g.tick(12); g.a = g.read8(0xD13A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x44DE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x44CD;
                if g.should_yield() { return; }
                continue;
            }
            0x44CD => {
                g.tick(16); g.push16(0x44D0); g.pc = 0x3E6D; return;
            }
            0x44D0 => {
                g.tick(8); g.alu_and(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x44DE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x44D4;
                if g.should_yield() { return; }
                continue;
            }
            0x44D4 => {
                g.tick(12); g.set_hl(0x430A);
                g.tick(8); g.d = 0x06;
                g.tick(8); g.b = 0x3D;
                g.tick(16); g.push16(0x44DE); g.pc = 0x3E84; return;
            }
            0x44DE => {
                g.tick(12); g.set_hl(0xD470);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x80);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x44EF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x44E6;
                if g.should_yield() { return; }
                continue;
            }
            0x44E6 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x44EA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x44E8;
                if g.should_yield() { return; }
                continue;
            }
            0x44E8 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.pc = 0x44EA;
                if g.should_yield() { return; }
            }
            0x44EA => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_cp(0x80);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x44EF;
                if g.should_yield() { return; }
                continue;
            }
            0x44EF => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD49B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x44F4 => {
                g.tick(16); g.push16(0x44F7); g.pc = 0x3ED7; return;
            }
            0x44F7 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.d = 0x00;
                g.pc = 0x44FA;
                if g.should_yield() { return; }
            }
            0x44FA => {
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0x4558);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12); g.set_de(0xD52A);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x450F); g.pc = 0x00B1; return;
            }
            0x450F => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFD8, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0x454C);
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x4524); g.pc = 0x3DA7; return;
            }
            0x4524 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4531;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4528;
                if g.should_yield() { return; }
                continue;
            }
            0x4528 => {
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x454B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4531;
                if g.should_yield() { return; }
                continue;
            }
            0x4531 => {
                g.tick(12); g.a = g.read8(0xD42E);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x454B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4538;
                if g.should_yield() { return; }
                continue;
            }
            0x4538 => {
                g.tick(16); g.push16(0x453B); g.pc = 0x10D5; return;
            }
            0x453B => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_and(0x01);
                g.tick(12); g.write8(0xD362, g.a);
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_and(0x01);
                g.tick(12); g.write8(0xD363, g.a);
                g.pc = 0x454B;
                if g.should_yield() { return; }
            }
            0x454B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4567 => {
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(8); g.alu_sub(0x4A);
                g.tick(8); g.push16(0x456C); g.pc = 0x0038; return;
            }
            0x456C => {
                g.tick(8); g.push16(0x456D); g.pc = 0x0038; return;
            }
            0x456D => {
                g.tick(8); g.push16(0x456E); g.pc = 0x0038; return;
            }
            0x456E => {
                g.tick(8); g.push16(0x456F); g.pc = 0x0038; return;
            }
            0x456F => {
                g.tick(4);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.d = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(8); g.write8(0xFF4A, g.a);
                g.tick(12);
                g.pc = 0x4592;
                if g.should_yield() { return; }
                continue;
            }
            0x4592 => {
                g.tick(8); g.push16(0x4593); g.pc = 0x0038; return;
            }
            0x4593 => {
                g.tick(4);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.alu_and(0x4A);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.push16(0x459D); g.pc = 0x0038; return;
            }
            0x459D => {
                g.tick(8); g.push16(0x459E); g.pc = 0x0038; return;
            }
            0x459E => {
                g.tick(8); g.push16(0x459F); g.pc = 0x0038; return;
            }
            0x459F => {
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.d = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(8); g.write8(0xFF4A, g.a);
                g.tick(12);
                g.pc = 0x45C2;
                if g.should_yield() { return; }
                continue;
            }
            0x45C2 => {
                g.tick(8); g.push16(0x45C3); g.pc = 0x0038; return;
            }
            0x45C3 => {
                g.tick(4);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.a = g.read8(0xFF5B);
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); g.op_rla();
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.push16(0x45CE); g.pc = 0x0038; return;
            }
            0x45CE => {
                g.tick(8); g.push16(0x45CF); g.pc = 0x0038; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_45cf(g: &mut Gb) {
    loop {
        match g.pc {
            0x45CF => {
                g.tick(4);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.a = g.read8(0xFF5B);
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); g.op_rla();
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.push16(0x45DA); g.pc = 0x0038; return;
            }
            0x45DA => {
                g.tick(8); g.push16(0x45DB); g.pc = 0x0038; return;
            }
            0x45DB => {
                g.tick(4);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.a = g.read8(0xFF7E);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(4); let v_t = g.h; g.alu_cp(v_t);
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(8); g.push16(0x45E4); g.pc = 0x0038; return;
            }
            0x45E4 => {
                g.tick(8); g.push16(0x45E5); g.pc = 0x0038; return;
            }
            0x45E5 => {
                g.tick(8); g.push16(0x45E6); g.pc = 0x0038; return;
            }
            0x45E6 => {
                g.tick(8); g.push16(0x45E7); g.pc = 0x0038; return;
            }
            0x45E7 => {
                g.tick(4);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.a = g.read8(0xFF5B);
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); g.op_rla();
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.push16(0x45F2); g.pc = 0x0038; return;
            }
            0x45F2 => {
                g.tick(8); g.push16(0x45F3); g.pc = 0x0038; return;
            }
            0x45F3 => {
                g.tick(4);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4660;
                    return;
                }
                g.tick(8);
                g.pc = 0x45F7;
                if g.should_yield() { return; }
                continue;
            }
            0x45F7 => {
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(8); g.push16(0x45FC); g.pc = 0x0038; return;
            }
            0x45FC => {
                g.tick(8); g.push16(0x45FD); g.pc = 0x0038; return;
            }
            0x45FD => {
                g.tick(8); g.push16(0x45FE); g.pc = 0x0038; return;
            }
            0x45FE => {
                g.tick(8); g.push16(0x45FF); g.pc = 0x0038; return;
            }
            0x45FF => {
                g.tick(12); g.set_bc(0x1019);
                g.tick(4); let v_t = g.h; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x466B;
                    return;
                }
                g.tick(8);
                g.pc = 0x4605;
                if g.should_yield() { return; }
                continue;
            }
            0x4605 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(8); g.push16(0x4608); g.pc = 0x0038; return;
            }
            0x4608 => {
                g.tick(8); g.push16(0x4609); g.pc = 0x0038; return;
            }
            0x4609 => {
                g.tick(8); g.push16(0x460A); g.pc = 0x0038; return;
            }
            0x460A => {
                g.tick(8); g.push16(0x460B); g.pc = 0x0038; return;
            }
            0x460B => {
                g.tick(12); g.set_bc(0xC01B);
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.push16(0x4615); g.pc = 0x0038; return;
            }
            0x4615 => {
                g.tick(8); g.push16(0x4616); g.pc = 0x0038; return;
            }
            0x4616 => {
                g.tick(8); g.push16(0x4617); g.pc = 0x0038; return;
            }
            0x4617 => {
                g.tick(4);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(8); g.push16(0x4620); g.pc = 0x0038; return;
            }
            0x4620 => {
                g.tick(8); g.push16(0x4621); g.pc = 0x0038; return;
            }
            0x4621 => {
                g.tick(8); g.push16(0x4622); g.pc = 0x0038; return;
            }
            0x4622 => {
                g.tick(8); g.push16(0x4623); g.pc = 0x0038; return;
            }
            0x4623 => {
                g.tick(4);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4626;
                if g.should_yield() { return; }
                continue;
            }
            0x4626 => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4); let v_t = g.h; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.sp);
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(8); g.push16(0x462C); g.pc = 0x0038; return;
            }
            0x462C => {
                g.tick(8); g.push16(0x462D); g.pc = 0x0038; return;
            }
            0x462D => {
                g.tick(8); g.push16(0x462E); g.pc = 0x0038; return;
            }
            0x462E => {
                g.tick(8); g.push16(0x462F); g.pc = 0x0038; return;
            }
            0x462F => {
                g.tick(12); g.set_bc(0xA01B);
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4634;
                if g.should_yield() { return; }
                continue;
            }
            0x4634 => {
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(8); g.push16(0x463B); g.pc = 0x0038; return;
            }
            0x463B => {
                g.tick(4);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_t = g.c; g.h = v_t;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4640;
                if g.should_yield() { return; }
                continue;
            }
            0x4640 => {
                g.tick(4);
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(8); g.push16(0x4644); g.pc = 0x0038; return;
            }
            0x4644 => {
                g.tick(8); g.push16(0x4645); g.pc = 0x0038; return;
            }
            0x4645 => {
                g.tick(8); g.push16(0x4646); g.pc = 0x0038; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_4646(g: &mut Gb) {
    loop {
        match g.pc {
            0x4646 => {
                g.tick(8); g.push16(0x4647); g.pc = 0x0038; return;
            }
            0x4647 => {
                g.tick(4);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x464A;
                if g.should_yield() { return; }
                continue;
            }
            0x464A => {
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); g.do_stop(); g.pc = 0x464D; return;
            }
            0x464D => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(8); g.push16(0x4650); g.pc = 0x0038; return;
            }
            0x4650 => {
                g.tick(8); g.push16(0x4651); g.pc = 0x0038; return;
            }
            0x4651 => {
                g.tick(8); g.push16(0x4652); g.pc = 0x0038; return;
            }
            0x4652 => {
                g.tick(8); g.push16(0x4653); g.pc = 0x0038; return;
            }
            0x4653 => {
                g.tick(4);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x46D2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4657;
                if g.should_yield() { return; }
                continue;
            }
            0x4657 => {
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4); g.pc = 0x4659; g.do_halt(); return;
            }
            0x4659 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rla();
                g.tick(8); g.push16(0x465E); g.pc = 0x0038; return;
            }
            0x465E => {
                g.tick(8); g.push16(0x465F); g.pc = 0x0038; return;
            }
            0x465F => {
                g.tick(4);
                g.pc = 0x4660;
                if g.should_yield() { return; }
            }
            0x4660 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.a = g.read8(0xFF77);
                g.tick(8); g.a = g.read8(0xFF71);
                g.tick(4); let v_t = g.d; g.l = v_t;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.push16(0x4669); g.pc = 0x0038; return;
            }
            0x4669 => {
                g.tick(8); g.push16(0x466A); g.pc = 0x0038; return;
            }
            0x466A => {
                g.tick(8); g.push16(0x466B); g.pc = 0x0038; return;
            }
            0x466B => {
                g.tick(12); g.set_bc(0x7019);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); g.do_stop(); g.pc = 0x4671; return;
            }
            0x4671 => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(8); g.push16(0x4674); g.pc = 0x0038; return;
            }
            0x4674 => {
                g.tick(8); g.push16(0x4675); g.pc = 0x0038; return;
            }
            0x4675 => {
                g.tick(8); g.push16(0x4676); g.pc = 0x0038; return;
            }
            0x4676 => {
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(12); g.set_bc(0x143C);
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(8); g.push16(0x4680); g.pc = 0x0038; return;
            }
            0x4680 => {
                g.tick(8); g.push16(0x4681); g.pc = 0x0038; return;
            }
            0x4681 => {
                g.tick(8); g.push16(0x4682); g.pc = 0x0038; return;
            }
            0x4682 => {
                g.tick(8); g.push16(0x4683); g.pc = 0x0038; return;
            }
            0x4683 => {
                g.tick(4);
                g.pc = 0x4684;
                if g.should_yield() { return; }
            }
            0x4684 => {
                g.tick(12); g.a = g.read8(0xDA47);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4689;
                if g.should_yield() { return; }
                continue;
            }
            0x4689 => {
                g.tick(12); g.set_hl(0xDA6E);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x468E;
                if g.should_yield() { return; }
                continue;
            }
            0x468E => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4691;
                if g.should_yield() { return; }
                continue;
            }
            0x4691 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x50);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4697;
                if g.should_yield() { return; }
                continue;
            }
            0x4697 => {
                g.tick(8); g.a = 0x50;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x46D2 => {
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); if !g.ime { g.ime_delay = 1; }
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.pc = 0x46DF; if g.should_yield() { return; }
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(12); g.set_bc(0x0749);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(4);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(8); g.push16(0x4712); g.pc = 0x0000; return;
            }
            0x4712 => {
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(8); g.ime = true; g.ime_delay = 0; g.pc = g.pop16(); return;
            }
            0x476C => {
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(8); g.h = 0x4B;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.h; g.c = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(8); g.sp = g.sp.wrapping_sub(1);
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.d; g.l = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); g.pc = 0x4806; g.do_halt(); return;
            }
            0x4806 => {
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.e; g.alu_and(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); g.op_rrca();
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(12); g.set_hl(0x8F4A);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.sp);
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.d; g.c = v_t;
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0xD54A;
                    return;
                }
                g.tick(12);
                g.pc = 0x484A;
                if g.should_yield() { return; }
                continue;
            }
            0x484A => {
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.pc = 0x484B;
                return;
            }
            0x4B62 => {
                g.tick(12); g.set_hl(0x4B95);
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD886, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B86;
                    return;
                }
                g.tick(8);
                g.pc = 0x4B77;
                if g.should_yield() { return; }
                continue;
            }
            0x4B77 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_de(0xD887);
                g.tick(12); g.set_bc(0x0014);
                g.tick(16); g.push16(0x4B81); g.pc = 0x00B1; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_4b81(g: &mut Gb) {
    loop {
        match g.pc {
            0x4B81 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0014);
                g.tick(8); g.alu_add_hl(g.bc());
                g.pc = 0x4B86;
                if g.should_yield() { return; }
            }
            0x4B86 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD8A3, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4B8C;
                if g.should_yield() { return; }
                continue;
            }
            0x4B8C => {
                g.tick(12); g.set_de(0xD8A4);
                g.tick(12); g.set_bc(0x0014);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x52ED => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0xC4);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x6374;
                    return;
                }
                g.tick(12);
                g.pc = 0x52FA;
                if g.should_yield() { return; }
                continue;
            }
            0x52FA => {
                g.tick(12); g.set_hl(0x5307);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); g.pc = g.hl(); return;
            }
            0x53AD => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x64B5;
                    return;
                }
                g.tick(12);
                g.pc = 0x53B4;
                if g.should_yield() { return; }
                continue;
            }
            0x53B4 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x64CA;
                    return;
                }
                g.tick(12);
                g.pc = 0x53B8;
                if g.should_yield() { return; }
                continue;
            }
            0x53B8 => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53D2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53BF;
                if g.should_yield() { return; }
                continue;
            }
            0x53BF => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53D2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53C3;
                if g.should_yield() { return; }
                continue;
            }
            0x53C3 => {
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(8); g.alu_cp(0x06);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53D2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53CA;
                if g.should_yield() { return; }
                continue;
            }
            0x53CA => {
                g.tick(12); g.a = g.read8(0xDA7F);
                g.tick(8); g.alu_cp(0x14);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x64F0;
                    return;
                }
                g.tick(12);
                g.pc = 0x53D2;
                if g.should_yield() { return; }
                continue;
            }
            0x53D2 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD11B, g.a);
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53E1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53DD;
                if g.should_yield() { return; }
                continue;
            }
            0x53DD => {
                g.tick(12); g.set_hl(0xDA46);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.pc = 0x53E1;
                if g.should_yield() { return; }
            }
            0x53E1 => {
                g.tick(16); g.push16(0x53E4); g.pc = 0x3E03; return;
            }
            0x53E4 => {
                g.tick(8); g.a = 0x43;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x53EC); g.pc = 0x371B; return;
            }
            0x53EC => {
                g.tick(12); g.set_hl(0x652C);
                g.tick(16); g.push16(0x53F2); g.pc = 0x3C36; return;
            }
            0x53F2 => {
                g.tick(12); g.set_hl(0x59AC);
                g.tick(8); g.b = 0x0F;
                g.tick(16); g.push16(0x53FA); g.pc = 0x3E84; return;
            }
            0x53FA => {
                g.tick(8); g.b = 0x10;
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x554A;
                    return;
                }
                g.tick(12);
                g.pc = 0x53FF;
                if g.should_yield() { return; }
                continue;
            }
            0x53FF => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x540C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5406;
                if g.should_yield() { return; }
                continue;
            }
            0x5406 => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x540C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x540A;
                if g.should_yield() { return; }
                continue;
            }
            0x540A => {
                g.tick(12);
                g.pc = 0x5432;
                if g.should_yield() { return; }
                continue;
            }
            0x540C => {
                g.tick(12); g.set_hl(0xD886);
                g.tick(12); g.set_de(0xD157);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x5418); g.pc = 0x00B1; return;
            }
            0x5418 => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x54D4;
                    return;
                }
                g.tick(12);
                g.pc = 0x5420;
                if g.should_yield() { return; }
                continue;
            }
            0x5420 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD11B, g.a);
                g.tick(12); g.a = g.read8(0xD74B);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                g.tick(8); g.b = 0x63;
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x554A;
                    return;
                }
                g.tick(12);
                g.pc = 0x542F;
                if g.should_yield() { return; }
                continue;
            }
            0x542F => {
                g.tick(16);
                g.pc = 0x54D4;
                return;
            }
            0x5432 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x93);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5443;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5439;
                if g.should_yield() { return; }
                continue;
            }
            0x5439 => {
                g.tick(12); g.a = g.read8(0xCFD7);
                g.tick(8); g.alu_cp(0x91);
                g.tick(8); g.b = 0x10;
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x554A;
                    return;
                }
                g.tick(12);
                g.pc = 0x5443;
                if g.should_yield() { return; }
                continue;
            }
            0x5443 => {
                g.tick(16); g.push16(0x5446); g.pc = 0x3E6D; return;
            }
            0x5446 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0xCF90);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x54D4;
                    return;
                }
                g.tick(12);
                g.pc = 0x5450;
                if g.should_yield() { return; }
                continue;
            }
            0x5450 => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5463;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5454;
                if g.should_yield() { return; }
                continue;
            }
            0x5454 => {
                g.tick(8); g.a = 0xC8;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5443;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5459;
                if g.should_yield() { return; }
                continue;
            }
            0x5459 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5463;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x545E;
                if g.should_yield() { return; }
                continue;
            }
            0x545E => {
                g.tick(8); g.a = 0x96;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5443;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5463;
                if g.should_yield() { return; }
                continue;
            }
            0x5463 => {
                g.tick(12); g.a = g.read8(0xCFE8);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5477;
                    return;
                }
                g.tick(8);
                g.pc = 0x5469;
                if g.should_yield() { return; }
                continue;
            }
            0x5469 => {
                g.tick(8); g.alu_and(0x27);
                g.tick(8); g.c = 0x0C;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5471;
                    return;
                }
                g.tick(8);
                g.pc = 0x546F;
                if g.should_yield() { return; }
                continue;
            }
            0x546F => {
                g.tick(8); g.c = 0x19;
                g.pc = 0x5471;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

