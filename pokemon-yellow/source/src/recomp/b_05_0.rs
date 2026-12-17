// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x05 (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_05_4000(g: &mut Gb) {
    loop {
        match g.pc {
            0x4000 => {
                g.tick(16); g.push16(0x4003); g.pc = 0x36C3; return;
            }
            0x4003 => {
                g.tick(12); g.set_de(0x5018);
                g.tick(12); g.set_hl(0x9600);
                g.tick(12); g.set_bc(0x0412);
                g.tick(16); g.push16(0x400F); g.pc = 0x15FE; return;
            }
            0x400F => {
                g.tick(12); g.set_de(0x6A28);
                g.tick(12); g.set_hl(0x9720);
                g.tick(12); g.set_bc(0x0E01);
                g.tick(16);
                g.pc = 0x15FE;
                return;
            }
            0x401B => {
                g.tick(16); g.push16(0x401E); g.pc = 0x4029; return;
            }
            0x401E => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x401F;
                if g.should_yield() { return; }
                continue;
            }
            0x401F => {
                g.tick(16); g.push16(0x4022); g.pc = 0x4061; return;
            }
            0x4022 => {
                g.tick(16); g.push16(0x4025); g.pc = 0x40B7; return;
            }
            0x4025 => {
                g.tick(16); g.push16(0x4028); g.pc = 0x4150; return;
            }
            0x4028 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4029 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x25);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x402F;
                if g.should_yield() { return; }
                continue;
            }
            0x402F => {
                g.tick(16); g.push16(0x4032); g.pc = 0x4193; return;
            }
            0x4032 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCFC3);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4040;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x403A;
                if g.should_yield() { return; }
                continue;
            }
            0x403A => {
                g.tick(12); g.a = g.read8(0xD3A7);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x405C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4040;
                if g.should_yield() { return; }
                continue;
            }
            0x4040 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xD3A7, g.a);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.a = 0x0B;
                g.tick(12); g.set_hl(0x423B);
                g.tick(16); g.push16(0x4050); g.pc = 0x3A74; return;
            }
            0x4050 => {
                g.tick(12); g.set_de(0xD39C);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x4059); g.pc = 0x00B1; return;
            }
            0x4059 => {
                g.tick(16); g.push16(0x405C); g.pc = 0x40B7; return;
            }
            0x405C => {
                g.tick(16); g.push16(0x405F); g.pc = 0x4150; return;
            }
            0x405F => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4061 => {
                g.tick(12); g.set_hl(0xD39C);
                g.tick(12); g.set_bc(0x000B);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x406B); g.pc = 0x166E; return;
            }
            0x406B => {
                g.tick(8); g.a = 0x3D;
                g.tick(12); g.write8(0xD39C, g.a);
                g.tick(12); g.set_hl(0xC110);
                g.tick(8); g.a = 0x0E;
                g.pc = 0x4075;
                if g.should_yield() { return; }
            }
            0x4075 => {
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4092;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x407A;
                if g.should_yield() { return; }
                continue;
            }
            0x407A => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16); g.push16(0x407E); g.pc = 0x40AC; return;
            }
            0x407E => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x408A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4080;
                if g.should_yield() { return; }
                continue;
            }
            0x4080 => {
                g.tick(12); g.set_de(0xD3A5);
                g.tick(8); g.b = 0x02;
                g.tick(16); g.push16(0x4088); g.pc = 0x409B; return;
            }
            0x4088 => {
                g.tick(12);
                g.pc = 0x4092;
                if g.should_yield() { return; }
                continue;
            }
            0x408A => {
                g.tick(12); g.set_de(0xD39C);
                g.tick(8); g.b = 0x09;
                g.tick(16); g.push16(0x4092); g.pc = 0x409B; return;
            }
            0x4092 => {
                g.tick(12); g.set_de(0x0010);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4075;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x409A;
                if g.should_yield() { return; }
                continue;
            }
            0x409A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x409B => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40A7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x409F;
                if g.should_yield() { return; }
                continue;
            }
            0x409F => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x40A1;
                if g.should_yield() { return; }
                continue;
            }
            0x40A1 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40AA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40A4;
                if g.should_yield() { return; }
                continue;
            }
            0x40A4 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12);
                g.pc = 0x409B;
                if g.should_yield() { return; }
                continue;
            }
            0x40A7 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x40AA => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x40AC => {
                g.tick(8); g.alu_cp(0x3D);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x40AF;
                if g.should_yield() { return; }
                continue;
            }
            0x40AF => {
                g.tick(8); g.alu_cp(0x47);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x40B5;
                    return;
                }
                g.tick(8);
                g.pc = 0x40B3;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_05_40b3(g: &mut Gb) {
    loop {
        match g.pc {
            0x40B3 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x40B5 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x40B7 => {
                g.tick(8); g.a = 0x00;
                g.pc = 0x40B9;
                if g.should_yield() { return; }
            }
            0x40B9 => {
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(8); g.alu_cp(0x09);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x40C7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40BF;
                if g.should_yield() { return; }
                continue;
            }
            0x40BF => {
                g.tick(16); g.push16(0x40C2); g.pc = 0x40E4; return;
            }
            0x40C2 => {
                g.tick(16); g.push16(0x40C5); g.pc = 0x40F5; return;
            }
            0x40C5 => {
                g.tick(12);
                g.pc = 0x40CA;
                if g.should_yield() { return; }
                continue;
            }
            0x40C7 => {
                g.tick(16); g.push16(0x40CA); g.pc = 0x40E4; return;
            }
            0x40CA => {
                g.tick(8); g.a = g.read8(0xFF8D);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_cp(0x0B);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40B9;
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
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x40D3;
                if g.should_yield() { return; }
            }
            0x40D3 => {
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(8); g.alu_cp(0x09);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x40DC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40D9;
                if g.should_yield() { return; }
                continue;
            }
            0x40D9 => {
                g.tick(16); g.push16(0x40DC); g.pc = 0x40F5; return;
            }
            0x40DC => {
                g.tick(8); g.a = g.read8(0xFF8D);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_cp(0x0B);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40D3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40E3;
                if g.should_yield() { return; }
                continue;
            }
            0x40E3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x40E4 => {
                g.tick(12); g.a = g.read8(0xCFC3);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x40EA;
                if g.should_yield() { return; }
                continue;
            }
            0x40EA => {
                g.tick(16); g.push16(0x40ED); g.pc = 0x412E; return;
            }
            0x40ED => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x40EE;
                if g.should_yield() { return; }
                continue;
            }
            0x40EE => {
                g.tick(16); g.push16(0x40F1); g.pc = 0x4108; return;
            }
            0x40F1 => {
                g.tick(16); g.push16(0x40F4); g.pc = 0x00C8; return;
            }
            0x40F4 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x40F5 => {
                g.tick(16); g.push16(0x40F8); g.pc = 0x412E; return;
            }
            0x40F8 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x40F9;
                if g.should_yield() { return; }
                continue;
            }
            0x40F9 => {
                g.tick(12); g.set_hl(0x00C0);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(16); g.push16(0x4102); g.pc = 0x4108; return;
            }
            0x4102 => {
                g.tick(8);
                g.h = g.h | 0x08;
                g.tick(16); g.push16(0x4107); g.pc = 0x00C8; return;
            }
            0x4107 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4108 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.a = g.read8(0xFF8D);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x4118);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x412E => {
                g.tick(8); g.a = g.read8(0xFF8D);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0xD39C);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x413A;
                if g.should_yield() { return; }
                continue;
            }
            0x413A => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.h = 0x00;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(12); g.set_de(0x42A9);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.c); g.c = v_r;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4150 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xC20E, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xC2FE, g.a);
                g.tick(8); g.a = 0x0E;
                g.tick(12); g.set_hl(0xC110);
                g.pc = 0x415F;
                if g.should_yield() { return; }
            }
            0x415F => {
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x416F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4165;
                if g.should_yield() { return; }
                continue;
            }
            0x4165 => {
                g.tick(16); g.push16(0x4168); g.pc = 0x4179; return;
            }
            0x4168 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_de(0x010E);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x416F;
                if g.should_yield() { return; }
            }
            0x416F => {
                g.tick(12); g.set_de(0x0010);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.a = g.read8(0xFF8D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x415F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4178;
                if g.should_yield() { return; }
                continue;
            }
            0x4178 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4179 => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x0B;
                g.tick(12); g.set_de(0xD39C);
                g.pc = 0x4181;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_05_4181(g: &mut Gb) {
    loop {
        match g.pc {
            0x4181 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x418D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4185;
                if g.should_yield() { return; }
                continue;
            }
            0x4185 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4181;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4189;
                if g.should_yield() { return; }
                continue;
            }
            0x4189 => {
                g.tick(8); g.a = 0x01;
                g.tick(12);
                g.pc = 0x4190;
                if g.should_yield() { return; }
                continue;
            }
            0x418D => {
                g.tick(8); g.a = 0x0D;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.pc = 0x4190;
                if g.should_yield() { return; }
            }
            0x4190 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4193 => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x41E6);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xF0);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x419E;
                if g.should_yield() { return; }
                continue;
            }
            0x419E => {
                g.tick(8); g.alu_cp(0xF8);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41C4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41A2;
                if g.should_yield() { return; }
                continue;
            }
            0x41A2 => {
                g.tick(12); g.set_hl(0x420B);
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x41AF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41AE;
                if g.should_yield() { return; }
                continue;
            }
            0x41AE => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x41AF;
                if g.should_yield() { return; }
            }
            0x41AF => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x01);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41BB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41B6;
                if g.should_yield() { return; }
                continue;
            }
            0x41B6 => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(12);
                g.pc = 0x41BE;
                if g.should_yield() { return; }
                continue;
            }
            0x41BB => {
                g.tick(12); g.a = g.read8(0xD361);
                g.pc = 0x41BE;
                if g.should_yield() { return; }
            }
            0x41BE => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x41C2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41C1;
                if g.should_yield() { return; }
                continue;
            }
            0x41C1 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x41C2;
                if g.should_yield() { return; }
            }
            0x41C2 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x41C4 => {
                g.tick(12); g.set_hl(0xD361);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x2B);
                g.tick(8); g.a = 0x01;
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x41CD;
                if g.should_yield() { return; }
                continue;
            }
            0x41CD => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x3E);
                g.tick(8); g.a = 0x0A;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x41D3;
                if g.should_yield() { return; }
                continue;
            }
            0x41D3 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x37);
                g.tick(8); g.b = 0x08;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x41DC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41DA;
                if g.should_yield() { return; }
                continue;
            }
            0x41DA => {
                g.tick(8); g.b = 0x0D;
                g.pc = 0x41DC;
                if g.should_yield() { return; }
            }
            0x41DC => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                g.tick(8); g.a = 0x0A;
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x41E3;
                if g.should_yield() { return; }
                continue;
            }
            0x41E3 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4431 => {
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rrca();
                g.tick(4); g.do_stop(); g.pc = 0x4435; return;
            }
            0x4435 => {
                g.tick(4); g.do_stop(); g.pc = 0x4437; return;
            }
            0x4437 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4478;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4439;
                if g.should_yield() { return; }
                continue;
            }
            0x4439 => {
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(8); g.sp = g.sp.wrapping_add(1);
                g.tick(8); g.a = g.read8(0xFFF0);
                g.tick(12); g.write8(0x08F8, (g.sp & 0xFF) as u8); g.write8(0x08F9, (g.sp >> 8) as u8);
                g.tick(12); let v_w = g.alu_add_sp(0x1C); g.set_hl(v_w);
                g.pc = 0x4448;
                return;
            }
            0x4478 => {
                g.tick(4); g.op_rla();
                g.tick(4); g.op_rra();
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); g.op_rrca();
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.op_rrca();
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.op_rrca();
                g.tick(12); g.write8(0xF8F8, (g.sp & 0xFF) as u8); g.write8(0xF8F9, (g.sp >> 8) as u8);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.pc = 0x4484;
                return;
            }
            0x48DF => {
                g.tick(8); g.a = 0x3E;
                g.tick(4); let v_t = g.h; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x48E5); g.pc = 0x1EFE; return;
                }
                g.tick(12);
                g.pc = 0x48E5;
                if g.should_yield() { return; }
                continue;
            }
            0x48E5 => {
                g.tick(8); g.push16(0x48E6); g.pc = 0x0018; return;
            }
            0x4993 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.sp = g.sp.wrapping_add(1);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.pc = 0x4998;
                if g.should_yield() { return; }
            }
            0x4998 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x49BB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x499C;
                if g.should_yield() { return; }
                continue;
            }
            0x499C => {
                g.tick(4); g.do_stop(); g.pc = 0x499E; return;
            }
            0x499D => {
                g.tick(8); g.e = 0x1F;
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rrca();
                g.tick(8); g.alu_or(0x2A);
                g.tick(4); let v_t = g.h; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x49A7); g.pc = 0x1EFE; return;
                }
                g.tick(12);
                g.pc = 0x49A7;
                if g.should_yield() { return; }
                continue;
            }
            0x499E => {
                g.tick(4); g.op_rra();
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rrca();
                g.tick(8); g.alu_or(0x2A);
                g.tick(4); let v_t = g.h; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x49A7); g.pc = 0x1EFE; return;
                }
                g.tick(12);
                g.pc = 0x49A7;
                if g.should_yield() { return; }
                continue;
            }
            0x49A7 => {
                g.tick(8); g.push16(0x49A8); g.pc = 0x0018; return;
            }
            0x49A8 => {
                g.tick(4); g.pc = g.hl(); return;
            }
            0x49BB => {
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x49DB;
                    return;
                }
                g.tick(8);
                g.pc = 0x49BE;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_05_49be(g: &mut Gb) {
    loop {
        match g.pc {
            0x49BE => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); g.op_rla();
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4);
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x49C4;
                if g.should_yield() { return; }
                continue;
            }
            0x49C4 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x49C5;
                if g.should_yield() { return; }
                continue;
            }
            0x49C5 => {
                g.tick(8); g.write8(0xFF20, g.a);
                g.tick(8); g.a = g.read8(0xFF10);
                g.tick(12); let v_w = g.alu_add_sp(0x08); g.set_hl(v_w);
                g.tick(12); let v_w = g.alu_add_sp(0x88); g.set_hl(v_w);
                g.tick(12); let v_w = g.alu_add_sp(0x78); g.set_hl(v_w);
                g.tick(12); let v_w = g.alu_add_sp(0x48); g.set_hl(v_w);
                g.tick(4); g.op_rra();
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); g.op_rra();
                g.tick(4); g.do_stop(); g.pc = 0x49D6; return;
            }
            0x49D6 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.pc = 0x49DB;
                if g.should_yield() { return; }
            }
            0x49DB => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.op_rra();
                g.tick(4); g.op_rra();
                g.tick(8); g.c = 0x0E;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(8); g.a = g.read8(0xFF10);
                g.tick(8); g.a = g.read8(0xFF70);
                g.tick(12); let v_w = g.alu_add_sp(0xE8); g.set_hl(v_w);
                g.pc = 0x49E9;
                return;
            }
            0x4BD4 => {
                g.tick(4);
                g.pc = 0x4BD5;
                if g.should_yield() { return; }
            }
            0x4BD5 => {
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(8); g.push16(0x4BD7); g.pc = 0x0038; return;
            }
            0x4BD7 => {
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4);
                g.tick(12);
                g.pc = 0x4BFA;
                if g.should_yield() { return; }
                continue;
            }
            0x4BF1 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); g.op_rra();
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.do_stop(); g.pc = 0x4BF9; return;
            }
            0x4BF9 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C3A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BFB;
                if g.should_yield() { return; }
                continue;
            }
            0x4BFA => {
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.pc = 0x4BFB;
                if g.should_yield() { return; }
            }
            0x4BFB => {
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4);
                g.tick(8); g.alu_adc(0xBF);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.push16(0x4C01); g.pc = 0x0038; return;
            }
            0x4C01 => {
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); let v_w = g.alu_add_sp(0x7C); g.set_hl(v_w);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x4C0B); g.pc = 0x847C; return;
                }
                g.tick(12);
                g.pc = 0x4C0B;
                if g.should_yield() { return; }
                continue;
            }
            0x4C0B => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4BD5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C0D;
                if g.should_yield() { return; }
                continue;
            }
            0x4C0D => {
                g.tick(4); g.do_stop(); g.pc = 0x4C0F; return;
            }
            0x4C0F => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BF1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C11;
                if g.should_yield() { return; }
                continue;
            }
            0x4C11 => {
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x29;
                g.tick(4); g.op_rra();
                g.tick(4); g.op_rra();
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(12); g.set_bc(0x0301);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(12); g.set_bc(0x3001);
                g.tick(8); g.a = g.read8(0xFF48);
                g.tick(12); let v_w = g.alu_add_sp(0x86); g.set_hl(v_w);
                g.tick(8); g.alu_cp(0xC5);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_xor(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sbc(v_t);
                g.tick(4); g.a = g.read8(0xFF00 | (g.c as u16));
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.pc = 0x4C2E;
                return;
            }
            0x4C3A => {
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); g.op_rra();
                g.tick(4); g.op_daa();
                g.tick(8); g.a = 0xE0;
                g.tick(8); g.push16(0x4C41); g.pc = 0x0038; return;
            }
            0x4C41 => {
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.alu_cp(0x7E);
                g.tick(8); g.alu_sbc(0x72);
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.pc = 0x4C4A;
                return;
            }
            0x5127 => {
                g.tick(4); g.a = g.read8(0xFF00 | (g.c as u16));
                g.tick(4); g.write8(g.de(), g.a);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x512A;
                if g.should_yield() { return; }
                continue;
            }
            0x512A => {
                g.tick(4); g.pc = g.hl(); return;
            }
            0x6552 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x65B3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6554;
                if g.should_yield() { return; }
                continue;
            }
            0x6554 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(8); g.sp = g.sp.wrapping_add(1);
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); g.op_rra();
                g.tick(8); g.e = 0x1F;
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rrca();
                g.pc = 0x6561;
                return;
            }
            0x65B3 => {
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rra();
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); g.op_rra();
                g.tick(4); g.do_stop(); g.pc = 0x65BC; return;
            }
            0x65BC => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x663D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65BE;
                if g.should_yield() { return; }
                continue;
            }
            0x65BE => {
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.write8(0xFFE0, g.a);
                g.tick(8); g.a = g.read8(0xFFF0);
                g.tick(12); let v_w = g.alu_add_sp(0x98); g.set_hl(v_w);
                g.tick(12); let v_w = g.alu_add_sp(0x08); g.set_hl(v_w);
                g.pc = 0x65CB;
                return;
            }
            0x663D => {
                g.tick(4); g.op_rra();
                g.tick(4); g.do_stop(); g.pc = 0x6640; return;
            }
            0x6640 => {
                g.tick(8); g.d = 0x00;
                g.tick(4);
                g.tick(8); g.write8(0xFFE0, g.a);
                g.tick(8); g.a = g.read8(0xFFF0);
                g.tick(12); let v_w = g.alu_add_sp(0xF8); g.set_hl(v_w);
                g.pc = 0x6649;
                if g.should_yield() { return; }
            }
            0x6649 => {
                g.tick(12); let v_w = g.alu_add_sp(0xF8); g.set_hl(v_w);
                g.tick(12); let v_w = g.alu_add_sp(0x78); g.set_hl(v_w);
                g.tick(12); let v_w = g.alu_add_sp(0x78); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x6649;
                if g.should_yield() { return; }
                continue;
            }
            0x7C31 => {
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x7C36); g.pc = 0x372F; return;
            }
            0x7C36 => {
                g.tick(12); g.set_hl(0xD022);
                g.tick(12); g.set_de(0xCCD7);
                g.tick(12); g.set_bc(0xD062);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7C4D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7C44;
                if g.should_yield() { return; }
                continue;
            }
            0x7C44 => {
                g.tick(12); g.set_hl(0xCFF3);
                g.tick(12); g.set_de(0xCCD8);
                g.tick(12); g.set_bc(0xD067);
                g.pc = 0x7C4D;
                if g.should_yield() { return; }
            }
            0x7C4D => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7C96;
                    return;
                }
                g.tick(8);
                g.pc = 0x7C52;
                if g.should_yield() { return; }
                continue;
            }
            0x7C52 => {
                g.tick(8); g.push16(g.bc());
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
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_de(0xFFF2);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_sbc(0x00);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7C9B;
                    return;
                }
                g.tick(8);
                g.pc = 0x7C6E;
                if g.should_yield() { return; }
                continue;
            }
            0x7C6E => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x10; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD354);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                g.tick(12); g.set_hl(0x7B83);
                g.tick(8); g.b = 0x0F;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7C85;
                    return;
                }
                g.tick(8);
                g.pc = 0x7C80;
                if g.should_yield() { return; }
                continue;
            }
            0x7C80 => {
                g.tick(12); g.set_hl(0x57AF);
                g.tick(8); g.b = 0x1E;
                g.pc = 0x7C85;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_05_7c85(g: &mut Gb) {
    loop {
        match g.pc {
            0x7C85 => {
                g.tick(16); g.push16(0x7C88); g.pc = 0x3E84; return;
            }
            0x7C88 => {
                g.tick(12); g.set_hl(0x7CA1);
                g.tick(16); g.push16(0x7C8E); g.pc = 0x3C36; return;
            }
            0x7C8E => {
                g.tick(12); g.set_hl(0x4E1F);
                g.tick(8); g.b = 0x0F;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x7C96 => {
                g.tick(12); g.set_hl(0x7CA6);
                g.tick(12);
                g.pc = 0x7C9E;
                if g.should_yield() { return; }
                continue;
            }
            0x7C9B => {
                g.tick(12); g.set_hl(0x7CAB);
                g.pc = 0x7C9E;
                if g.should_yield() { return; }
            }
            0x7C9E => {
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x7DBB => {
                g.tick(12); g.set_hl(0xD31D);
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFDC, g.a);
                g.pc = 0x7DC4;
                if g.should_yield() { return; }
            }
            0x7DC4 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7DC8;
                if g.should_yield() { return; }
                continue;
            }
            0x7DC8 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DD3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7DCB;
                if g.should_yield() { return; }
                continue;
            }
            0x7DCB => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFFDC);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFFDC, g.a);
                g.tick(12);
                g.pc = 0x7DC4;
                if g.should_yield() { return; }
                continue;
            }
            0x7DD3 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF95, g.a);
                g.tick(8); g.a = g.read8(0xFFDC);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0xD31C);
                g.tick(16);
                g.pc = 0x2ABD;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

