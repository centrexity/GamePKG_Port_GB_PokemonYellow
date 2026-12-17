// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x3C (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_3c_4000(g: &mut Gb) {
    loop {
        match g.pc {
            0x4000 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x408E);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.c = 0x04;
                g.pc = 0x4011;
                if g.should_yield() { return; }
            }
            0x4011 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4019;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4014;
                if g.should_yield() { return; }
                continue;
            }
            0x4014 => {
                g.tick(16); g.push16(0x4017); g.pc = 0x1E64; return;
            }
            0x4017 => {
                g.tick(12);
                g.pc = 0x4011;
                if g.should_yield() { return; }
                continue;
            }
            0x4019 => {
                g.tick(4); g.ime = false; g.ime_delay = 0;
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = 0x80;
                g.tick(8); g.write8(0xFF26, g.a);
                g.tick(8); g.a = 0x77;
                g.tick(8); g.write8(0xFF24, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF1A, g.a);
                g.tick(12); g.set_hl(0xFF30);
                g.tick(12); g.set_de(0xCBFC);
                g.pc = 0x402D;
                if g.should_yield() { return; }
            }
            0x402D => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.a = 0xFF;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.alu_cp(0x40);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x402D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4038;
                if g.should_yield() { return; }
                continue;
            }
            0x4038 => {
                g.tick(8); g.a = 0x80;
                g.tick(8); g.write8(0xFF1A, g.a);
                g.tick(8); g.a = g.read8(0xFF25);
                g.tick(8); g.alu_or(0x44);
                g.tick(8); g.write8(0xFF25, g.a);
                g.tick(8); g.a = 0xFF;
                g.tick(8); g.write8(0xFF1B, g.a);
                g.tick(8); g.a = 0x20;
                g.tick(8); g.write8(0xFF1C, g.a);
                g.tick(8); g.a = 0xFF;
                g.tick(8); g.write8(0xFF1D, g.a);
                g.tick(8); g.a = 0x87;
                g.tick(8); g.write8(0xFF1E, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(16); g.push16(0x4057); g.pc = 0x0150; return;
            }
            0x4057 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC0F3, g.a);
                g.tick(12); g.write8(0xC0F4, g.a);
                g.tick(8); g.a = 0x80;
                g.tick(8); g.write8(0xFF26, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF1A, g.a);
                g.tick(12); g.set_hl(0xFF30);
                g.tick(12); g.set_de(0xCBFC);
                g.pc = 0x406B;
                if g.should_yield() { return; }
            }
            0x406B => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.alu_cp(0x40);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x406B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4073;
                if g.should_yield() { return; }
                continue;
            }
            0x4073 => {
                g.tick(8); g.a = 0x80;
                g.tick(8); g.write8(0xFF1A, g.a);
                g.tick(8); g.a = g.read8(0xFF25);
                g.tick(8); g.alu_and(0xBB);
                g.tick(8); g.write8(0xFF25, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC02A, g.a);
                g.tick(12); g.write8(0xC02B, g.a);
                g.tick(12); g.write8(0xC02C, g.a);
                g.tick(12); g.write8(0xC02D, g.a);
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(4); if !g.ime { g.ime_delay = 1; }
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x410C => {
                g.tick(12); g.a = g.read8(0xC103);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xC105);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0xCFC4);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x412D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x411A;
                if g.should_yield() { return; }
                continue;
            }
            0x411A => {
                g.tick(12); g.set_hl(0xD42F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(12); g.write8(0xD360, g.a);
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(12); g.write8(0xD361, g.a);
                g.pc = 0x412D;
                if g.should_yield() { return; }
            }
            0x412D => {
                g.tick(12); g.a = g.read8(0xCFC4);
                g.tick(8); g.alu_cp(0x07);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4220;
                    return;
                }
                g.tick(12);
                g.pc = 0x4135;
                if g.should_yield() { return; }
                continue;
            }
            0x4135 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x414C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x413A;
                if g.should_yield() { return; }
                continue;
            }
            0x413A => {
                g.tick(12); g.a = g.read8(0xD525);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_and(0xE0);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.alu_add(0x02);
                g.tick(8); g.alu_and(0x1F);
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(12); g.write8(0xD525, g.a);
                g.tick(12);
                g.pc = 0x4197;
                if g.should_yield() { return; }
                continue;
            }
            0x414C => {
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4162;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4150;
                if g.should_yield() { return; }
                continue;
            }
            0x4150 => {
                g.tick(12); g.a = g.read8(0xD525);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_and(0xE0);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.alu_sub(0x02);
                g.tick(8); g.alu_and(0x1F);
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(12); g.write8(0xD525, g.a);
                g.tick(12);
                g.pc = 0x4197;
                if g.should_yield() { return; }
                continue;
            }
            0x4162 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x417E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4167;
                if g.should_yield() { return; }
                continue;
            }
            0x4167 => {
                g.tick(12); g.a = g.read8(0xD525);
                g.tick(8); g.alu_add(0x40);
                g.tick(12); g.write8(0xD525, g.a);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4197;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4171;
                if g.should_yield() { return; }
                continue;
            }
            0x4171 => {
                g.tick(12); g.a = g.read8(0xD526);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_or(0x98);
                g.tick(12); g.write8(0xD526, g.a);
                g.tick(12);
                g.pc = 0x4197;
                if g.should_yield() { return; }
                continue;
            }
            0x417E => {
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4197;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4182;
                if g.should_yield() { return; }
                continue;
            }
            0x4182 => {
                g.tick(12); g.a = g.read8(0xD525);
                g.tick(8); g.alu_sub(0x40);
                g.tick(12); g.write8(0xD525, g.a);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4197;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x418C;
                if g.should_yield() { return; }
                continue;
            }
            0x418C => {
                g.tick(12); g.a = g.read8(0xD526);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_or(0x98);
                g.tick(12); g.write8(0xD526, g.a);
                g.pc = 0x4197;
                if g.should_yield() { return; }
            }
            0x4197 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x419B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x419B;
                if g.should_yield() { return; }
                continue;
            }
            0x419B => {
                g.tick(12); g.set_hl(0xD363);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41B3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41A5;
                if g.should_yield() { return; }
                continue;
            }
            0x41A5 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD4E2);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(12); g.set_de(0xD35E);
                g.tick(16); g.push16(0x41B1); g.pc = 0x4248; return;
            }
            0x41B1 => {
                g.tick(12);
                g.pc = 0x41F5;
                if g.should_yield() { return; }
                continue;
            }
            0x41B3 => {
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41C6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41B7;
                if g.should_yield() { return; }
                continue;
            }
            0x41B7 => {
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD4E2);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(12); g.set_de(0xD35E);
                g.tick(16); g.push16(0x41C4); g.pc = 0x4252; return;
            }
            0x41C4 => {
                g.tick(12);
                g.pc = 0x41F5;
                if g.should_yield() { return; }
                continue;
            }
            0x41C6 => {
                g.tick(12); g.set_hl(0xD362);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41E1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41D0;
                if g.should_yield() { return; }
                continue;
            }
            0x41D0 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD4E1);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(12); g.set_de(0xD35E);
                g.tick(12); g.a = g.read8(0xD368);
                g.tick(16); g.push16(0x41DF); g.pc = 0x425C; return;
            }
            0x41DF => {
                g.tick(12);
                g.pc = 0x41F5;
                if g.should_yield() { return; }
                continue;
            }
            0x41E1 => {
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41F5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41E5;
                if g.should_yield() { return; }
                continue;
            }
            0x41E5 => {
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD4E1);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(12); g.set_de(0xD35E);
                g.tick(12); g.a = g.read8(0xD368);
                g.tick(16); g.push16(0x41F5); g.pc = 0x4268; return;
            }
            0x41F5 => {
                g.tick(16); g.push16(0x41F8); g.pc = 0x0B06; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3c_41f8(g: &mut Gb) {
    loop {
        match g.pc {
            0x41F8 => {
                g.tick(12); g.a = g.read8(0xC103);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4204;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41FF;
                if g.should_yield() { return; }
                continue;
            }
            0x41FF => {
                g.tick(16); g.push16(0x4202); g.pc = 0x0BB6; return;
            }
            0x4202 => {
                g.tick(12);
                g.pc = 0x4220;
                if g.should_yield() { return; }
                continue;
            }
            0x4204 => {
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x420D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4208;
                if g.should_yield() { return; }
                continue;
            }
            0x4208 => {
                g.tick(16); g.push16(0x420B); g.pc = 0x0B95; return;
            }
            0x420B => {
                g.tick(12);
                g.pc = 0x4220;
                if g.should_yield() { return; }
                continue;
            }
            0x420D => {
                g.tick(12); g.a = g.read8(0xC105);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4219;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4214;
                if g.should_yield() { return; }
                continue;
            }
            0x4214 => {
                g.tick(16); g.push16(0x4217); g.pc = 0x0BD7; return;
            }
            0x4217 => {
                g.tick(12);
                g.pc = 0x4220;
                if g.should_yield() { return; }
                continue;
            }
            0x4219 => {
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4220;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x421D;
                if g.should_yield() { return; }
                continue;
            }
            0x421D => {
                g.tick(16); g.push16(0x4220); g.pc = 0x0C0C; return;
            }
            0x4220 => {
                g.tick(12); g.a = g.read8(0xC103);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xC105);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0xC114);
                g.tick(8); g.e = 0x0F;
                g.pc = 0x422F;
                if g.should_yield() { return; }
            }
            0x422F => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x0E;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x422F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x423D;
                if g.should_yield() { return; }
                continue;
            }
            0x423D => {
                g.tick(8); g.a = g.read8(0xFFAF);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.write8(0xFFAF, g.a);
                g.tick(8); g.a = g.read8(0xFFAE);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4248 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_add(0x01);
                g.tick(4); g.write8(g.de(), g.a);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x424D;
                if g.should_yield() { return; }
                continue;
            }
            0x424D => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4252 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_sub(0x01);
                g.tick(4); g.write8(g.de(), g.a);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4257;
                if g.should_yield() { return; }
                continue;
            }
            0x4257 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x425C => {
                g.tick(8); g.alu_add(0x06);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4263;
                if g.should_yield() { return; }
                continue;
            }
            0x4263 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4268 => {
                g.tick(8); g.alu_add(0x06);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x426F;
                if g.should_yield() { return; }
                continue;
            }
            0x426F => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4274 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD434, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF0B, g.a);
                g.tick(12); g.write8(0xD6FF, g.a);
                g.tick(12); g.write8(0xD056, g.a);
                g.tick(12); g.write8(0xD35C, g.a);
                g.tick(12); g.write8(0xCF10, g.a);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(12); g.write8(0xCC57, g.a);
                g.tick(12); g.write8(0xCD60, g.a);
                g.tick(8); g.write8(0xFF9F, g.a);
                g.tick(8); g.write8(0xFFA0, g.a);
                g.tick(8); g.write8(0xFFA1, g.a);
                g.tick(16); g.push16(0x4299); g.pc = 0x35C3; return;
            }
            0x4299 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x42C7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x429B;
                if g.should_yield() { return; }
                continue;
            }
            0x429B => {
                g.tick(12); g.a = g.read8(0xD346);
                g.tick(8); g.write8(0xFF9F, g.a);
                g.tick(12); g.a = g.read8(0xD347);
                g.tick(8); g.write8(0xFFA0, g.a);
                g.tick(12); g.a = g.read8(0xD348);
                g.tick(8); g.write8(0xFFA1, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFA2, g.a);
                g.tick(8); g.write8(0xFFA3, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFFA4, g.a);
                g.tick(8); g.a = 0x0D;
                g.tick(16); g.push16(0x42B8); g.pc = 0x3EB4; return;
            }
            0x429F => {
                g.tick(4); let v_t = g.a; g.alu_sbc(v_t);
                g.tick(12); g.a = g.read8(0xD347);
                g.tick(8); g.write8(0xFFA0, g.a);
                g.tick(12); g.a = g.read8(0xD348);
                g.tick(8); g.write8(0xFFA1, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFA2, g.a);
                g.tick(8); g.write8(0xFFA3, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFFA4, g.a);
                g.tick(8); g.a = 0x0D;
                g.tick(16); g.push16(0x42B8); g.pc = 0x3EB4; return;
            }
            0x42B8 => {
                g.tick(8); g.a = g.read8(0xFFA2);
                g.tick(12); g.write8(0xD346, g.a);
                g.tick(8); g.a = g.read8(0xFFA3);
                g.tick(12); g.write8(0xD347, g.a);
                g.tick(8); g.a = g.read8(0xFFA4);
                g.tick(12); g.write8(0xD348, g.a);
                g.pc = 0x42C7;
                if g.should_yield() { return; }
            }
            0x42C7 => {
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xF7; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x07;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x42DA => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x5C);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42EE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42E1;
                if g.should_yield() { return; }
                continue;
            }
            0x42E1 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0x42FA);
                g.pc = 0x42E5;
                if g.should_yield() { return; }
            }
            0x42E5 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42F4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42E9;
                if g.should_yield() { return; }
                continue;
            }
            0x42E9 => {
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42E5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42ED;
                if g.should_yield() { return; }
                continue;
            }
            0x42ED => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x42EE => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x42F4 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x44FA => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); g.op_rrca();
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); g.op_rrca();
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); g.op_rrca();
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(8); g.push16(0x452C); g.pc = 0x0038; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3c_452c(g: &mut Gb) {
    loop {
        match g.pc {
            0x452C => {
                g.tick(8); g.push16(g.af());
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rrca();
                g.pc = 0x452F;
                return;
            }
            0x4A82 => {
                g.tick(12); g.a = g.read8(0xD471);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4A88;
                if g.should_yield() { return; }
                continue;
            }
            0x4A88 => {
                g.tick(12); g.a = g.read8(0xD6FF);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4A8D;
                if g.should_yield() { return; }
                continue;
            }
            0x4A8D => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0x4B4D);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x4A97); g.pc = 0x3E84; return;
            }
            0x4A97 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4A9C;
                if g.should_yield() { return; }
                continue;
            }
            0x4A9C => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCFCA);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(12); g.set_hl(0x5831);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x4AAE); g.pc = 0x3E84; return;
            }
            0x4AAE => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x4AB6); g.pc = 0x159B; return;
            }
            0x4AB6 => {
                g.tick(12); g.set_hl(0x4BA1);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x4ABE); g.pc = 0x3E84; return;
            }
            0x4ABE => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E0D => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x4E18;
                if g.should_yield() { return; }
            }
            0x4E18 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4EA4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E2C;
                if g.should_yield() { return; }
                continue;
            }
            0x4E2C => {
                g.tick(4);
                g.tick(4);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4E68;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E30;
                if g.should_yield() { return; }
                continue;
            }
            0x4E30 => {
                g.tick(12);
                g.pc = 0x4E4E;
                if g.should_yield() { return; }
                continue;
            }
            0x4E4E => {
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x4E51); g.pc = 0x0038; return;
            }
            0x4E51 => {
                g.tick(8); g.push16(0x4E52); g.pc = 0x0038; return;
            }
            0x4E52 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(12); g.set_bc(0x0C03);
                g.tick(8); g.e = 0xC0;
                g.tick(8); g.write8(0xFF00, g.a);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x4E68;
                if g.should_yield() { return; }
            }
            0x4E68 => {
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(8); g.e = 0xFE;
                g.tick(8); g.alu_cp(0x0C);
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(12);
                g.pc = 0x4EAA;
                if g.should_yield() { return; }
                continue;
            }
            0x4E73 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(12); g.set_bc(0x0001);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); g.write8(g.bc(), g.a);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4E85;
                if g.should_yield() { return; }
                continue;
            }
            0x4E85 => {
                g.tick(4);
                g.tick(8); g.write8(0xFF00, g.a);
                g.tick(4);
                g.tick(8); g.write8(0xFF40, g.a);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(12); g.set_bc(0x8B83);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4);
                g.tick(4);
                g.pc = 0x4EA4;
                if g.should_yield() { return; }
            }
            0x4EA4 => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4);
                g.tick(4); g.op_rlca();
                g.tick(4);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); g.op_rlca();
                g.pc = 0x4EAA;
                if g.should_yield() { return; }
            }
            0x4EAA => {
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4);
                g.tick(4); g.write8(g.bc(), g.a);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4EAF;
                if g.should_yield() { return; }
                continue;
            }
            0x4EAF => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(8); g.write8(0xFF30, g.a);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4EB5;
                if g.should_yield() { return; }
                continue;
            }
            0x4EB5 => {
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(12); g.set_bc(0x0101);
                g.tick(12); g.set_bc(0x0001);
                g.tick(12); g.set_bc(0x0000);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EE8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4ED8;
                if g.should_yield() { return; }
                continue;
            }
            0x4ED8 => {
                g.tick(4); let v_t = g.h; g.b = v_t;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4EDB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EDB;
                if g.should_yield() { return; }
                continue;
            }
            0x4EDB => {
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(4); let v_t = g.h; g.b = v_t;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4F07;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EDF;
                if g.should_yield() { return; }
                continue;
            }
            0x4EDF => {
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4);
                g.tick(12);
                g.pc = 0x4EFE;
                if g.should_yield() { return; }
                continue;
            }
            0x4EE8 => {
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_t = g.c; g.alu_and(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4EF7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EF6;
                if g.should_yield() { return; }
                continue;
            }
            0x4EF6 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x4EF7;
                if g.should_yield() { return; }
            }
            0x4EF7 => {
                g.tick(12); g.write8(0x1C22, (g.sp & 0xFF) as u8); g.write8(0x1C23, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(8); g.a = 0x22;
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.pc = 0x4EFE;
                if g.should_yield() { return; }
            }
            0x4EFE => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x4F07;
                if g.should_yield() { return; }
            }
            0x4F07 => {
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x4F12;
                if g.should_yield() { return; }
            }
            0x4F12 => {
                g.tick(12); g.set_hl(0x4F21);
                g.tick(16); g.push16(0x4F18); g.pc = 0x3C36; return;
            }
            0x4F18 => {
                g.tick(8); g.a = 0x28;
                g.tick(16); g.push16(0x4F1D); g.pc = 0x118B; return;
            }
            0x4F1D => {
                g.tick(16); g.push16(0x4F20); g.pc = 0x373E; return;
            }
            0x4F20 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F26 => {
                g.tick(12); g.set_hl(0x41C6);
                g.tick(8); g.b = 0x1C;
                g.tick(16); g.push16(0x4F2E); g.pc = 0x3E84; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3c_4f2e(g: &mut Gb) {
    loop {
        match g.pc {
            0x4F2E => {
                g.tick(16); g.push16(0x4F31); g.pc = 0x16DD; return;
            }
            0x4F31 => {
                g.tick(8); g.c = 0x64;
                g.tick(16); g.push16(0x4F36); g.pc = 0x372F; return;
            }
            0x4F36 => {
                g.tick(16); g.push16(0x4F39); g.pc = 0x0061; return;
            }
            0x4F39 => {
                g.tick(8); g.a = 0xA7;
                g.tick(8); g.write8(0xFF4B, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF43, g.a);
                g.tick(8); g.write8(0xFF42, g.a);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(8); g.write8(0xFFAF, g.a);
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(8); g.write8(0xFF4A, g.a);
                g.tick(16); g.push16(0x4F4D); g.pc = 0x504D; return;
            }
            0x4F4D => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(16); g.push16(0x4F53); g.pc = 0x507B; return;
            }
            0x4F53 => {
                g.tick(12); g.set_hl(0xC4B8);
                g.tick(16); g.push16(0x4F59); g.pc = 0x507B; return;
            }
            0x4F59 => {
                g.tick(8); g.a = 0xC0;
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x4F60); g.pc = 0x3021; return;
            }
            0x4F60 => {
                g.tick(16); g.push16(0x4F63); g.pc = 0x007B; return;
            }
            0x4F63 => {
                g.tick(16); g.push16(0x4F66); g.pc = 0x2233; return;
            }
            0x4F66 => {
                g.tick(12); g.set_hl(0x9C00);
                g.tick(16); g.push16(0x4F6C); g.pc = 0x5040; return;
            }
            0x4F6C => {
                g.tick(12); g.set_hl(0x9800);
                g.tick(16); g.push16(0x4F72); g.pc = 0x5040; return;
            }
            0x4F72 => {
                g.tick(8); g.c = 0x1F;
                g.tick(8); g.a = 0xC7;
                g.tick(16); g.push16(0x4F79); g.pc = 0x2211; return;
            }
            0x4F79 => {
                g.tick(8); g.c = 0x80;
                g.tick(16); g.push16(0x4F7E); g.pc = 0x372F; return;
            }
            0x4F7E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(12); g.write8(0xCD3E, g.a);
                g.tick(16);
                g.pc = 0x50B6;
                return;
            }
            0x4F88 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0x4FA0);
                g.tick(8); g.b = 0x04;
                g.pc = 0x4F91;
                if g.should_yield() { return; }
            }
            0x4F91 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x4F97); g.pc = 0x3021; return;
            }
            0x4F97 => {
                g.tick(8); g.c = 0x05;
                g.tick(16); g.push16(0x4F9C); g.pc = 0x372F; return;
            }
            0x4F9C => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F91;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F9F;
                if g.should_yield() { return; }
                continue;
            }
            0x4F9F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4FA4 => {
                g.tick(12); g.set_hl(0x9C00);
                g.tick(16); g.push16(0x4FAA); g.pc = 0x5040; return;
            }
            0x4FAA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xFF40);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x4FB5); g.pc = 0x36EC; return;
            }
            0x4FB5 => {
                g.tick(16); g.push16(0x4FB8); g.pc = 0x5083; return;
            }
            0x4FB8 => {
                g.tick(16); g.push16(0x4FBB); g.pc = 0x500C; return;
            }
            0x4FBB => {
                g.tick(12); g.set_hl(0x980C);
                g.tick(16); g.push16(0x4FC1); g.pc = 0x5040; return;
            }
            0x4FC1 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x4FC7); g.pc = 0x3700; return;
            }
            0x4FC7 => {
                g.tick(12); g.set_hl(0x9800);
                g.tick(16); g.push16(0x4FCD); g.pc = 0x5040; return;
            }
            0x4FCD => {
                g.tick(8); g.a = 0xFC;
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x4FD4); g.pc = 0x3021; return;
            }
            0x4FD4 => {
                g.tick(12); g.set_hl(0xFF40);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xF7; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.b = 0x00;
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x4FE4); g.pc = 0x4FFF; return;
            }
            0x4FE4 => {
                g.tick(16); g.push16(0x4FE7); g.pc = 0x508E; return;
            }
            0x4FE7 => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x4FEC); g.pc = 0x4FFF; return;
            }
            0x4FEC => {
                g.tick(16); g.push16(0x4FEF); g.pc = 0x5097; return;
            }
            0x4FEF => {
                g.tick(8); g.c = 0x08;
                g.tick(16); g.push16(0x4FF4); g.pc = 0x4FFF; return;
            }
            0x4FF4 => {
                g.tick(8); g.a = 0xC0;
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x4FFB); g.pc = 0x3021; return;
            }
            0x4FFB => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4FFF => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(8); g.alu_add(0x08);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16); g.push16(0x5008); g.pc = 0x1E64; return;
            }
            0x5008 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FFF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x500B;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3c_500b(g: &mut Gb) {
    loop {
        match g.pc {
            0x500B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x500C => {
                g.tick(12); g.set_hl(0xCD3E);
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x5028);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(12); g.set_hl(0xC420);
                g.tick(16); g.push16(0x5024); g.pc = 0x132F; return;
            }
            0x5024 => {
                g.tick(16); g.push16(0x5027); g.pc = 0x1149; return;
            }
            0x5027 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5040 => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.write8(0xFFBC, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.write8(0xFFBD, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16);
                g.pc = 0x3DDB;
                return;
            }
            0x504D => {
                g.tick(16); g.push16(0x5050); g.pc = 0x3683; return;
            }
            0x5050 => {
                g.tick(12); g.set_hl(0x8800);
                g.tick(12); g.set_bc(0x0400);
                g.tick(16); g.push16(0x5059); g.pc = 0x5071; return;
            }
            0x5059 => {
                g.tick(16); g.push16(0x505C); g.pc = 0x36A3; return;
            }
            0x505C => {
                g.tick(12); g.set_hl(0x9600);
                g.tick(12); g.set_bc(0x0100);
                g.tick(16); g.push16(0x5065); g.pc = 0x5071; return;
            }
            0x5065 => {
                g.tick(12); g.set_hl(0x97E0);
                g.tick(12); g.set_bc(0x0010);
                g.tick(8); g.a = 0xFF;
                g.tick(16); g.push16(0x5070); g.pc = 0x166E; return;
            }
            0x5070 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5071 => {
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5071;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x507A;
                if g.should_yield() { return; }
                continue;
            }
            0x507A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x507B => {
                g.tick(12); g.set_bc(0x0050);
                g.tick(8); g.a = 0x7E;
                g.tick(16);
                g.pc = 0x166E;
                return;
            }
            0x5083 => {
                g.tick(12); g.set_hl(0xC3F0);
                g.tick(12); g.set_bc(0x00C8);
                g.tick(8); g.a = 0x7F;
                g.tick(16);
                g.pc = 0x166E;
                return;
            }
            0x508E => {
                g.tick(12); g.set_hl(0xC3F0);
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x5095); g.pc = 0x50A0; return;
            }
            0x5095 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5097 => {
                g.tick(12); g.set_hl(0xC3FA);
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x509E); g.pc = 0x50A0; return;
            }
            0x509E => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x50A0 => {
                g.tick(8); g.b = 0x0A;
                g.tick(8); g.c = 0x0A;
                g.tick(8); g.a = 0x7F;
                g.pc = 0x50A6;
                if g.should_yield() { return; }
            }
            0x50A6 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.pc = 0x50A8;
                if g.should_yield() { return; }
            }
            0x50A8 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50A8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50AC;
                if g.should_yield() { return; }
                continue;
            }
            0x50AC => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0014);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50A6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50B5;
                if g.should_yield() { return; }
                continue;
            }
            0x50B5 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x50B6 => {
                g.tick(12); g.set_de(0x5171);
                g.tick(8); g.push16(g.de());
                g.pc = 0x50BA;
                if g.should_yield() { return; }
            }
            0x50BA => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.set_hl(0xC421);
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x50C2); g.pc = 0x5083; return;
            }
            0x50C2 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x50C3;
                if g.should_yield() { return; }
            }
            0x50C3 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.push16(g.de());
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50EF;
                    return;
                }
                g.tick(8);
                g.pc = 0x50CA;
                if g.should_yield() { return; }
                continue;
            }
            0x50CA => {
                g.tick(8); g.alu_cp(0xFE);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50F6;
                    return;
                }
                g.tick(8);
                g.pc = 0x50CE;
                if g.should_yield() { return; }
                continue;
            }
            0x50CE => {
                g.tick(8); g.alu_cp(0xFD);
                g.pc = 0x50D0;
                if g.should_yield() { return; }
            }
            0x50D0 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5100;
                    return;
                }
                g.tick(8);
                g.pc = 0x50D2;
                if g.should_yield() { return; }
                continue;
            }
            0x50D2 => {
                g.tick(8); g.alu_cp(0xFC);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5107;
                    return;
                }
                g.tick(8);
                g.pc = 0x50D6;
                if g.should_yield() { return; }
                continue;
            }
            0x50D6 => {
                g.tick(8); g.alu_cp(0xFB);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50E4;
                    return;
                }
                g.tick(8);
                g.pc = 0x50DA;
                if g.should_yield() { return; }
                continue;
            }
            0x50DA => {
                g.tick(8); g.alu_cp(0xFA);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x510E;
                    return;
                }
                g.tick(8);
                g.pc = 0x50DE;
                if g.should_yield() { return; }
                continue;
            }
            0x50DE => {
                g.tick(16); g.push16(0x50E1); g.pc = 0x5154; return;
            }
            0x50E1 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12);
                g.pc = 0x50C3;
                if g.should_yield() { return; }
                continue;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3c_50e4(g: &mut Gb) {
    loop {
        match g.pc {
            0x50E4 => {
                g.tick(8); g.b = 0x01;
                g.tick(12); g.set_hl(0x4340);
                g.tick(16); g.push16(0x50EC); g.pc = 0x3E84; return;
            }
            0x50EC => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12);
                g.pc = 0x50C3;
                return;
            }
            0x50EF => {
                g.tick(16); g.push16(0x50F2); g.pc = 0x4F88; return;
            }
            0x50F2 => {
                g.tick(8); g.c = 0x66;
                g.tick(12);
                g.pc = 0x50F8;
                if g.should_yield() { return; }
                continue;
            }
            0x50F6 => {
                g.tick(8); g.c = 0x7A;
                g.pc = 0x50F8;
                if g.should_yield() { return; }
            }
            0x50F8 => {
                g.tick(16); g.push16(0x50FB); g.pc = 0x372F; return;
            }
            0x50FB => {
                g.tick(16); g.push16(0x50FE); g.pc = 0x4FA4; return;
            }
            0x50FE => {
                g.tick(12);
                g.pc = 0x50BA;
                return;
            }
            0x5100 => {
                g.tick(16); g.push16(0x5103); g.pc = 0x4F88; return;
            }
            0x5103 => {
                g.tick(8); g.c = 0x84;
                g.tick(12);
                g.pc = 0x5109;
                if g.should_yield() { return; }
                continue;
            }
            0x5107 => {
                g.tick(8); g.c = 0x98;
                g.pc = 0x5109;
                if g.should_yield() { return; }
            }
            0x5109 => {
                g.tick(16); g.push16(0x510C); g.pc = 0x372F; return;
            }
            0x510C => {
                g.tick(12);
                g.pc = 0x50BA;
                return;
            }
            0x510E => {
                g.tick(16); g.push16(0x5111); g.pc = 0x5113; return;
            }
            0x5111 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5113 => {
                g.tick(8); g.c = 0x18;
                g.tick(16); g.push16(0x5118); g.pc = 0x372F; return;
            }
            0x5118 => {
                g.tick(16); g.push16(0x511B); g.pc = 0x5083; return;
            }
            0x511B => {
                g.tick(12); g.set_de(0x581B);
                g.tick(12); g.set_hl(0x9600);
                g.tick(12); g.set_bc(0x3C0A);
                g.tick(16); g.push16(0x5127); g.pc = 0x15FE; return;
            }
            0x5127 => {
                g.tick(12); g.set_hl(0xC444);
                g.tick(12); g.set_de(0x513A);
                g.tick(16); g.push16(0x5130); g.pc = 0x1723; return;
            }
            0x5130 => {
                g.tick(12); g.set_hl(0xC458);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(16); g.push16(0x5137); g.pc = 0x1723; return;
            }
            0x5137 => {
                g.tick(16);
                g.pc = 0x4F88;
                return;
            }
            0x5154 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x51E3);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0xFF;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(16); g.push16(0x516B); g.pc = 0x1723; return;
            }
            0x516B => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0028);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x52B4 => {
                g.tick(4); let v_t = g.c; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(12); g.a = g.read8(0x8093);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(8); g.sp = g.hl();
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(8); g.sp = g.hl();
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(12); g.a = g.read8(0x9489);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); if !g.ime { g.ime_delay = 1; }
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.pc = 0x52FE; if g.should_yield() { return; }
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); if !g.ime { g.ime_delay = 1; }
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.pc = 0x530D; if g.should_yield() { return; }
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(12); g.a = g.read8(0x9380);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(8); g.sp = g.hl();
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(12); let v_w = g.alu_add_sp(0x93); g.set_hl(v_w);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(12); let v_w = g.alu_add_sp(0x93); g.set_hl(v_w);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(8); g.sp = g.hl();
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(8); g.sp = g.hl();
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(8); g.sp = g.hl();
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(12); g.a = g.read8(0x8098);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(8); g.sp = g.hl();
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(12); let v_w = g.alu_add_sp(0x8A); g.set_hl(v_w);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(12); let v_w = g.alu_add_sp(0x91); g.set_hl(v_w);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(12); let v_w = g.alu_add_sp(0x85); g.set_hl(v_w);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(8); g.sp = g.hl();
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(8); g.sp = g.hl();
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(8); g.sp = g.hl();
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(8); g.sp = g.hl();
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(12); g.a = g.read8(0x8A80);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(8); g.sp = g.hl();
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(12); g.a = g.read8(0x8093);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(12); g.a = g.read8(0x808C);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x547B;
                return;
            }
            0x58BB => {
                g.tick(12); g.set_hl(0x58C2);
                g.tick(16); g.push16(0x58C1); g.pc = 0x3C36; return;
            }
            0x58C1 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58C7 => {
                g.tick(12); g.set_hl(0x58E4);
                g.tick(12); g.a = g.read8(0xD355);
                g.tick(8); g.alu_cp(0x7F);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58DB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58D1;
                if g.should_yield() { return; }
                continue;
            }
            0x58D1 => {
                g.tick(12); g.a = g.read8(0xD750);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58DB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58D8;
                if g.should_yield() { return; }
                continue;
            }
            0x58D8 => {
                g.tick(12); g.set_hl(0x58DF);
                g.pc = 0x58DB;
                if g.should_yield() { return; }
            }
            0x58DB => {
                g.tick(16); g.push16(0x58DE); g.pc = 0x3C36; return;
            }
            0x58DE => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58E9 => {
                g.tick(12); g.set_hl(0x5902);
                g.tick(16); g.push16(0x58EF); g.pc = 0x3C36; return;
            }
            0x58EF => {
                g.tick(16); g.push16(0x58F2); g.pc = 0x35EF; return;
            }
            0x58F2 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0x5907);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58FE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58FB;
                if g.should_yield() { return; }
                continue;
            }
            0x58FB => {
                g.tick(12); g.set_hl(0x590C);
                g.pc = 0x58FE;
                if g.should_yield() { return; }
            }
            0x58FE => {
                g.tick(16); g.push16(0x5901); g.pc = 0x3C36; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3c_5901(g: &mut Gb) {
    loop {
        match g.pc {
            0x5901 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5911 => {
                g.tick(12); g.set_hl(0x5927);
                g.tick(12); g.a = g.read8(0xD74A);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x591E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x591B;
                if g.should_yield() { return; }
                continue;
            }
            0x591B => {
                g.tick(12); g.set_hl(0x5922);
                g.pc = 0x591E;
                if g.should_yield() { return; }
            }
            0x591E => {
                g.tick(16); g.push16(0x5921); g.pc = 0x3C36; return;
            }
            0x5921 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x592C => {
                g.tick(12); g.set_hl(0x5945);
                g.tick(16); g.push16(0x5932); g.pc = 0x3C36; return;
            }
            0x5932 => {
                g.tick(16); g.push16(0x5935); g.pc = 0x3415; return;
            }
            0x5935 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(8); g.a = 0x80;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD5F3, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x594A => {
                g.tick(12); g.a = g.read8(0xD74B);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5972;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5951;
                if g.should_yield() { return; }
                continue;
            }
            0x5951 => {
                g.tick(12); g.set_hl(0x5979);
                g.tick(16); g.push16(0x5957); g.pc = 0x3C36; return;
            }
            0x5957 => {
                g.tick(12); g.set_bc(0xF201);
                g.tick(16); g.push16(0x595D); g.pc = 0x3E3F; return;
            }
            0x595D => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x596B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x595F;
                if g.should_yield() { return; }
                continue;
            }
            0x595F => {
                g.tick(12); g.set_hl(0x597E);
                g.tick(16); g.push16(0x5965); g.pc = 0x3C36; return;
            }
            0x5965 => {
                g.tick(12); g.set_hl(0xD74B);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x596B => {
                g.tick(12); g.set_hl(0x5989);
                g.tick(16); g.push16(0x5971); g.pc = 0x3C36; return;
            }
            0x5971 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5972 => {
                g.tick(12); g.set_hl(0x5984);
                g.tick(16); g.push16(0x5978); g.pc = 0x3C36; return;
            }
            0x5978 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x598E => {
                g.tick(12); g.set_hl(0x59B6);
                g.tick(16); g.push16(0x5994); g.pc = 0x3C36; return;
            }
            0x5994 => {
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x5999); g.pc = 0x372F; return;
            }
            0x5999 => {
                g.tick(16); g.push16(0x599C); g.pc = 0x35EF; return;
            }
            0x599C => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59AF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59A2;
                if g.should_yield() { return; }
                continue;
            }
            0x59A2 => {
                g.tick(12); g.set_hl(0x59BB);
                g.tick(16); g.push16(0x59A8); g.pc = 0x3C36; return;
            }
            0x59A8 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD5F3, g.a);
                g.tick(12);
                g.pc = 0x59B5;
                if g.should_yield() { return; }
                continue;
            }
            0x59AF => {
                g.tick(12); g.set_hl(0x59C0);
                g.tick(16); g.push16(0x59B5); g.pc = 0x3C36; return;
            }
            0x59B5 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59BD => {
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x59C5;
                if g.should_yield() { return; }
            }
            0x59C5 => {
                g.tick(12); g.set_hl(0x59CC);
                g.tick(16); g.push16(0x59CB); g.pc = 0x3C36; return;
            }
            0x59CB => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59D1 => {
                g.tick(12); g.set_hl(0x59D8);
                g.tick(16); g.push16(0x59D7); g.pc = 0x3C36; return;
            }
            0x59D7 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59DD => {
                g.tick(12); g.set_hl(0x59E4);
                g.tick(16); g.push16(0x59E3); g.pc = 0x3C36; return;
            }
            0x59E3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59F1 => {
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(12); g.set_hl(0x59FC);
                g.tick(16); g.push16(0x59FB); g.pc = 0x3C36; return;
            }
            0x59FB => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A01 => {
                g.tick(12); g.set_hl(0x5A0A);
                g.tick(8); g.b = 0x0C;
                g.tick(16); g.push16(0x5A09); g.pc = 0x4A82; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3c_5a09(g: &mut Gb) {
    loop {
        match g.pc {
            0x5A09 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A0F => {
                g.tick(12); g.a = g.read8(0xD76E);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A69;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5A16;
                if g.should_yield() { return; }
                continue;
            }
            0x5A16 => {
                g.tick(12); g.a = g.read8(0xD729);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A24;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5A1D;
                if g.should_yield() { return; }
                continue;
            }
            0x5A1D => {
                g.tick(12); g.set_hl(0x5A70);
                g.tick(16); g.push16(0x5A23); g.pc = 0x3C36; return;
            }
            0x5A23 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A24 => {
                g.tick(12); g.set_hl(0x5A75);
                g.tick(16); g.push16(0x5A2A); g.pc = 0x3C36; return;
            }
            0x5A2A => {
                g.tick(16); g.push16(0x5A2D); g.pc = 0x35EF; return;
            }
            0x5A2D => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A62;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5A33;
                if g.should_yield() { return; }
                continue;
            }
            0x5A33 => {
                g.tick(8); g.a = 0xB1;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(16); g.push16(0x5A3E); g.pc = 0x2E93; return;
            }
            0x5A3E => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_bc(0xB10A);
                g.tick(16); g.push16(0x5A49); g.pc = 0x3E59; return;
            }
            0x5A49 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5A4A;
                if g.should_yield() { return; }
                continue;
            }
            0x5A4A => {
                g.tick(12); g.a = g.read8(0xCCD3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x5A51); g.pc = 0x3852; return;
                }
                g.tick(12);
                g.pc = 0x5A51;
                if g.should_yield() { return; }
                continue;
            }
            0x5A51 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_hl(0x5A7A);
                g.tick(16); g.push16(0x5A5C); g.pc = 0x3C36; return;
            }
            0x5A5C => {
                g.tick(12); g.set_hl(0xD76E);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A62 => {
                g.tick(12); g.set_hl(0x5A80);
                g.tick(16); g.push16(0x5A68); g.pc = 0x3C36; return;
            }
            0x5A68 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A69 => {
                g.tick(12); g.set_hl(0x5A85);
                g.tick(16); g.push16(0x5A6F); g.pc = 0x3C36; return;
            }
            0x5A6F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A8A => {
                g.tick(12); g.set_hl(0x5A91);
                g.tick(16); g.push16(0x5A90); g.pc = 0x3C36; return;
            }
            0x5A90 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A96 => {
                g.tick(12); g.set_hl(0x5A9D);
                g.tick(16); g.push16(0x5A9C); g.pc = 0x3C36; return;
            }
            0x5A9C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5AC6 => {
                g.tick(12); g.set_hl(0x5ACD);
                g.tick(16); g.push16(0x5ACC); g.pc = 0x3C36; return;
            }
            0x5ACC => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5AD2 => {
                g.tick(12); g.set_hl(0xD7BE);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(0, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5AF3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5ADB;
                if g.should_yield() { return; }
                continue;
            }
            0x5ADB => {
                g.tick(12); g.set_hl(0x5AFA);
                g.tick(16); g.push16(0x5AE1); g.pc = 0x3C36; return;
            }
            0x5AE1 => {
                g.tick(12); g.set_bc(0x1401);
                g.tick(16); g.push16(0x5AE7); g.pc = 0x3E3F; return;
            }
            0x5AE7 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5AEE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5AE9;
                if g.should_yield() { return; }
                continue;
            }
            0x5AE9 => {
                g.tick(12); g.set_hl(0x5AFF);
                g.tick(12);
                g.pc = 0x5AF6;
                if g.should_yield() { return; }
                continue;
            }
            0x5AEE => {
                g.tick(12); g.set_hl(0x5B0A);
                g.tick(12);
                g.pc = 0x5AF6;
                if g.should_yield() { return; }
                continue;
            }
            0x5AF3 => {
                g.tick(12); g.set_hl(0x5B05);
                g.pc = 0x5AF6;
                if g.should_yield() { return; }
            }
            0x5AF6 => {
                g.tick(16); g.push16(0x5AF9); g.pc = 0x3C36; return;
            }
            0x5AF9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B0F => {
                g.tick(12); g.set_hl(0x5B16);
                g.tick(16); g.push16(0x5B15); g.pc = 0x3C36; return;
            }
            0x5B15 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B1B => {
                g.tick(12); g.set_hl(0x5B22);
                g.tick(16); g.push16(0x5B21); g.pc = 0x3C36; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

