// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x0C (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_0c_4337(g: &mut Gb) {
    loop {
        match g.pc {
            0x4337 => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x4339); g.pc = 0x0010; return;
            }
            0x4339 => {
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                g.tick(4); let v_t = g.e; g.alu_and(v_t);
                g.tick(4); let v_t = g.d; g.alu_xor(v_t);
                g.tick(4); let v_t = g.e; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5355;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4341;
                if g.should_yield() { return; }
                continue;
            }
            0x4341 => {
                g.tick(8); g.write8(g.hl(), 0x3C);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_xor(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.b; g.alu_xor(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x4349;
                return;
            }
            0x4947 => {
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.e; g.alu_and(v_t);
                g.tick(4); let v_t = g.c; g.alu_and(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(0x494D); g.pc = 0x0038; return;
            }
            0x494D => {
                if !g.flag_c() {
                    g.tick(16); g.push16(0x4950); g.pc = 0x5068; return;
                }
                g.tick(12);
                g.pc = 0x4950;
                if g.should_yield() { return; }
                continue;
            }
            0x4950 => {
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(8); g.alu_cp(0xA3);
                g.tick(4); let v_t = g.c; g.alu_xor(v_t);
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                g.pc = 0x4964;
                return;
            }
            0x4967 => {
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0xE54E);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                g.tick(4);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x243D;
                    return;
                }
                g.tick(12);
                g.pc = 0x4973;
                if g.should_yield() { return; }
                continue;
            }
            0x4973 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4947;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4976;
                return;
            }
            0x5068 => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(12); g.write8(0x6011, (g.sp & 0xFF) as u8); g.write8(0x6012, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(8); g.h = 0x34;
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.d = 0x82;
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0xCE24;
                    return;
                }
                g.tick(12);
                g.pc = 0x5080;
                if g.should_yield() { return; }
                continue;
            }
            0x507E => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(8); g.alu_adc(0xD6);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(12); g.set_de(0x5196);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x50EC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x508A;
                if g.should_yield() { return; }
                continue;
            }
            0x5080 => {
                g.tick(8); g.alu_sub(0x42);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(12); g.set_de(0x5196);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x50EC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x508A;
                if g.should_yield() { return; }
                continue;
            }
            0x508A => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_xor(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sbc(v_t);
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(12); g.sp = 0x6249;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.h = 0xA5;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(8); g.write8(g.hl(), 0xA8);
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_t = g.h; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x50EC => {
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(8); g.alu_add(0xB3);
                g.tick(8); g.alu_add_hl(g.de());
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x507E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50F2;
                if g.should_yield() { return; }
                continue;
            }
            0x50F2 => {
                g.tick(8); g.push16(0x50F3); g.pc = 0x0010; return;
            }
            0x50F3 => {
                g.tick(8); g.alu_add(0x13);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(12); g.sp = 0x9A29;
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); let v_t = g.l; g.alu_and(v_t);
                g.tick(4); let v_t = g.h; g.alu_xor(v_t);
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(8); g.write8(0xFF91, g.a);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_xor(v_t);
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_and(v_t);
                g.tick(8); g.sp = g.sp.wrapping_add(1);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.pc = 0x5115;
                return;
            }
            0x5355 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.push16(0x5358); g.pc = 0x0038; return;
            }
            0x5358 => {
                g.tick(4); let v_t = g.e; g.alu_and(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.alu_or(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0xB0AA;
                    return;
                }
                g.tick(12);
                g.pc = 0x5360;
                if g.should_yield() { return; }
                continue;
            }
            0x5360 => {
                g.tick(4); g.op_daa();
                g.tick(8); g.write8(g.hl(), 0x09);
                g.tick(4); let v_t = g.e; g.alu_or(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(8); g.alu_and(0x90);
                g.tick(12); g.sp = 0x82C5;
                g.tick(12); g.set_de(0x54B4);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4967;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5370;
                if g.should_yield() { return; }
                continue;
            }
            0x5370 => {
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); g.pc = 0x5378; g.do_halt(); return;
            }
            0x5378 => {
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.h; g.alu_and(v_t);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0x3267, (g.sp & 0xFF) as u8); g.write8(0x3268, (g.sp >> 8) as u8);
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(12); g.write8(0x44CB, g.a);
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); g.do_stop(); g.pc = 0x5387; return;
            }
            0x5387 => {
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.op_rrca();
                g.tick(4); let v_t = g.d; g.alu_xor(v_t);
                g.tick(8); g.alu_or(0x52);
                g.tick(8); g.alu_add(0xAD);
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_t = g.e; g.alu_or(v_t);
                g.tick(8); g.push16(g.bc());
                if g.flag_z() {
                    g.tick(16); g.push16(0x539D); g.pc = 0xACB0; return;
                }
                g.tick(12);
                g.pc = 0x539D;
                if g.should_yield() { return; }
                continue;
            }
            0x539D => {
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_t = g.c; g.alu_xor(v_t);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.h; g.l = v_t;
                g.tick(12); g.set_de(0x4D3A);
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD241, (g.sp & 0xFF) as u8); g.write8(0xD242, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

