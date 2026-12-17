// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x0B (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_0b_430a(g: &mut Gb) {
    loop {
        match g.pc {
            0x430A => {
                g.tick(8); g.alu_add(0x33);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.l; g.alu_or(v_t);
                g.tick(8);
                let v_t = g.d; g.cb_bit(3, v_t);
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.pc = 0x431A;
                if g.should_yield() { return; }
            }
            0x431A => {
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_sbc(v_t);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12); g.set_hl(0xA962);
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.l; g.alu_xor(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x432E;
                if g.should_yield() { return; }
                continue;
            }
            0x432E => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(4); g.op_daa();
                g.pc = 0x4332;
                if g.should_yield() { return; }
            }
            0x4332 => {
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.b; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4398;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x433B;
                if g.should_yield() { return; }
                continue;
            }
            0x433B => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x4C89;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x433E;
                if g.should_yield() { return; }
                continue;
            }
            0x433E => {
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(8); g.h = 0x90;
                g.tick(8); g.write8(0xFF50, g.a);
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                g.tick(8); g.push16(g.hl());
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4332;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4347;
                if g.should_yield() { return; }
                continue;
            }
            0x4347 => {
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.h; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(16); g.sp = g.alu_add_sp(0x85);
                g.tick(12);
                g.pc = 0x431A;
                if g.should_yield() { return; }
                continue;
            }
            0x4398 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x4399;
                return;
            }
            0x4C89 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4);
                g.tick(8); g.push16(0x4C8C); g.pc = 0x0038; return;
            }
            0x4C8C => {
                g.tick(8); g.push16(0x4C8D); g.pc = 0x0008; return;
            }
            0x4C8D => {
                g.tick(12); g.write8(0x91E0, g.a);
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); g.ime = false; g.ime_delay = 0;
                g.tick(8); g.push16(0x4C96); g.pc = 0x0038; return;
            }
            0x4C96 => {
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.alu_cp(0x91);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.e; g.alu_xor(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4F9D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4C9E;
                if g.should_yield() { return; }
                continue;
            }
            0x4C9E => {
                g.tick(8); g.push16(0x4C9F); g.pc = 0x0038; return;
            }
            0x4C9F => {
                g.tick(8); g.push16(0x4CA0); g.pc = 0x0028; return;
            }
            0x4CA0 => {
                g.tick(8); g.push16(0x4CA1); g.pc = 0x0038; return;
            }
            0x4CA1 => {
                g.tick(8); g.alu_and(0x55);
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.d; g.l = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(0x4CA9); g.pc = 0x0038; return;
            }
            0x4CA9 => {
                g.tick(8); g.push16(0x4CAA); g.pc = 0x0038; return;
            }
            0x4CAA => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(0x4CAC); g.pc = 0x0038; return;
            }
            0x4CAC => {
                g.tick(8); g.push16(0x4CAD); g.pc = 0x0010; return;
            }
            0x4CAD => {
                g.tick(4); let v_t = g.b; g.alu_xor(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(8); g.push16(0x4CB7); g.pc = 0x0010; return;
            }
            0x4F9D => {
                g.tick(4); let v_t = g.b; g.l = v_t;
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); g.op_rra();
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.b; g.alu_xor(v_t);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5848;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4FAB;
                if g.should_yield() { return; }
                continue;
            }
            0x4FAB => {
                g.tick(8); g.push16(0x4FAC); g.pc = 0x0010; return;
            }
            0x4FAC => {
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(16); g.sp = g.alu_add_sp(0xA8);
                g.tick(8); g.alu_sbc(0x34);
                g.tick(4); let v_t = g.b; g.alu_xor(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.push16(0x4FB6); g.pc = 0x0030; return;
            }
            0x4FB6 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.d; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5848 => {
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.set_de(0x263D);
                g.pc = 0x584C;
                return;
            }
            0x620E => {
                g.tick(4); let v_t = g.d; g.alu_sbc(v_t);
                g.pc = 0x620F;
                if g.should_yield() { return; }
            }
            0x620F => {
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x627C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6212;
                if g.should_yield() { return; }
                continue;
            }
            0x6212 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(8); g.push16(0x6215); g.pc = 0x0020; return;
            }
            0x6215 => {
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_and(v_t);
                g.pc = 0x621D;
                return;
            }
            0x627C => {
                g.tick(4); g.op_rra();
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(12); g.sp = 0xA3A0;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(4); g.write8(0xFF00 | (g.c as u16), g.a);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(12); g.sp = 0xD6A8;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x620F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x628D;
                if g.should_yield() { return; }
                continue;
            }
            0x628D => {
                g.tick(4); g.a = g.read8(g.de());
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x6894;
                    return;
                }
                g.tick(12);
                g.pc = 0x6291;
                return;
            }
            0x6492 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.write8(0xFF00 | (g.c as u16), g.a);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(12); g.sp = 0x6572;
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(8); g.alu_add(0x5A);
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(8); g.sp = g.sp.wrapping_add(1);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(8); g.alu_xor(0xC1);
                g.tick(4); g.do_stop(); g.pc = 0x64AB; return;
            }
            0x64AB => {
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x620E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x64B0;
                if g.should_yield() { return; }
                continue;
            }
            0x64B0 => {
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.sp = g.sp.wrapping_sub(1);
                g.tick(12); g.set_de(0x5248);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); g.op_rla();
                g.tick(4); g.write8(0xFF00 | (g.c as u16), g.a);
                g.tick(8); g.alu_and(0x15);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(8); g.h = 0x56;
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.h; g.alu_or(v_t);
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.b = 0x09;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(8); g.h = 0x4C;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(12);
                g.pc = 0x6522;
                if g.should_yield() { return; }
                continue;
            }
            0x6522 => {
                g.tick(12); g.set_hl(0x4D35);
                g.tick(8); g.push16(0x6526); g.pc = 0x0028; return;
            }
            0x6526 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_and(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6583;
                    return;
                }
                g.tick(8);
                g.pc = 0x652B;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0b_652b(g: &mut Gb) {
    loop {
        match g.pc {
            0x652B => {
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x38AA;
                    return;
                }
                g.tick(12);
                g.pc = 0x652E;
                if g.should_yield() { return; }
                continue;
            }
            0x652E => {
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_t = g.a; g.alu_or(v_t);
                g.tick(4); let v_t = g.e; g.d = v_t;
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.l = v_t;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_t = g.d; g.alu_xor(v_t);
                g.tick(8); g.sp = g.sp.wrapping_add(1);
                g.tick(4); let v_t = g.d; g.alu_xor(v_t);
                g.tick(4); let v_t = g.b; g.alu_xor(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x653F); g.pc = 0xA9D9; return;
                }
                g.tick(12);
                g.pc = 0x653F;
                if g.should_yield() { return; }
                continue;
            }
            0x653F => {
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_and(v_t);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6543;
                if g.should_yield() { return; }
                continue;
            }
            0x6543 => {
                g.tick(4);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65BF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x654B;
                if g.should_yield() { return; }
                continue;
            }
            0x654B => {
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); g.pc = g.hl(); return;
            }
            0x6583 => {
                g.tick(4); let v_t = g.h; g.alu_sbc(v_t);
                g.tick(12); g.set_de(0xCAD8);
                g.tick(8); g.push16(0x6588); g.pc = 0x0030; return;
            }
            0x6588 => {
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_t = g.l; g.alu_or(v_t);
                g.tick(12); g.write8(0x4160, (g.sp & 0xFF) as u8); g.write8(0x4161, (g.sp >> 8) as u8);
                g.tick(12); g.a = g.read8(0x6409);
                g.tick(8); g.alu_sub(0xA8);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                g.tick(4);
                g.tick(12); g.write8(0x8CDE, (g.sp & 0xFF) as u8); g.write8(0x8CDF, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); g.a = g.read8(0xFF00 | (g.c as u16));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_t = g.l; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.alu_or(0x8C);
                if !g.flag_c() {
                    g.tick(16); g.push16(0x65A7); g.pc = 0xE97F; return;
                }
                g.tick(12);
                g.pc = 0x65A7;
                if g.should_yield() { return; }
                continue;
            }
            0x65A7 => {
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(12); g.sp = 0x5A60;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(12); g.set_hl(0x8D63);
                g.tick(4); g.a = g.read8(0xFF00 | (g.c as u16));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x65B6;
                if g.should_yield() { return; }
                continue;
            }
            0x65B1 => {
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); g.a = g.read8(0xFF00 | (g.c as u16));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x65B6;
                if g.should_yield() { return; }
                continue;
            }
            0x65B6 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.d; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); g.op_rla();
                g.tick(8); g.write8(0xFF5A, g.a);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.pc = 0x65BF;
                if g.should_yield() { return; }
            }
            0x65BF => {
                g.tick(4); let v_t = g.l; g.alu_or(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.e; g.alu_and(v_t);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_xor(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.d; g.alu_xor(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.l = 0x2D;
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x8653;
                    return;
                }
                g.tick(12);
                g.pc = 0x65D0;
                if g.should_yield() { return; }
                continue;
            }
            0x65D0 => {
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                g.tick(4); g.write8(0xFF00 | (g.c as u16), g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sbc(v_t);
                g.tick(8); g.l = 0xA2;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_and(v_t);
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(4); let v_t = g.h; g.c = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(8); g.b = 0x55;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.l = 0x16;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12); let v_w = g.alu_add_sp(0xDA); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x65B1;
                if g.should_yield() { return; }
                continue;
            }
            0x6894 => {
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.b; g.l = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.d; g.alu_xor(v_t);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.alu_add_hl(g.de());
                g.pc = 0x689A;
                return;
            }
            0x6DB8 => {
                g.tick(4); let v_t = g.c; g.alu_and(v_t);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_sbc(v_t);
                g.tick(12); let v_w = g.alu_add_sp(0xA4); g.set_hl(v_w);
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(8); g.alu_sub(0xE0);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(12); g.write8(0x54CA, (g.sp & 0xFF) as u8); g.write8(0x54CB, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); g.pc = g.hl(); return;
            }
            0x7D25 => {
                g.tick(12); g.a = g.read8(0xD05A);
                g.tick(8); g.alu_and(0x7F);
                g.tick(8); g.alu_cp(0x0A);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7D2D;
                if g.should_yield() { return; }
                continue;
            }
            0x7D2D => {
                g.tick(12); g.set_hl(0x7D38);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7D35;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7D32;
                if g.should_yield() { return; }
                continue;
            }
            0x7D32 => {
                g.tick(12); g.set_hl(0x7D3D);
                g.pc = 0x7D35;
                if g.should_yield() { return; }
            }
            0x7D35 => {
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x7D42 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD172);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x7D4E); g.pc = 0x3A74; return;
            }
            0x7D4E => {
                g.tick(12); g.a = g.read8(0xD0DF);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.c = 0x04;
                g.pc = 0x7D54;
                if g.should_yield() { return; }
            }
            0x7D54 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7D5D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7D58;
                if g.should_yield() { return; }
                continue;
            }
            0x7D58 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7D54;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7D5B;
                if g.should_yield() { return; }
                continue;
            }
            0x7D5B => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7D5D => {
                g.tick(12); g.set_hl(0x7D65);
                g.tick(16); g.push16(0x7D63); g.pc = 0x3C36; return;
            }
            0x7D63 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7D6A => {
                g.tick(12); g.set_hl(0x4E18);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x7D72); g.pc = 0x3E84; return;
            }
            0x7D72 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7D73;
                if g.should_yield() { return; }
                continue;
            }
            0x7D73 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD430, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7D79 => {
                g.tick(8); g.a = 0x00;
                g.tick(16); g.push16(0x7D7E); g.pc = 0x3E99; return;
            }
            0x7D7E => {
                g.tick(16); g.push16(0x7D81); g.pc = 0x7D85; return;
            }
            0x7D81 => {
                g.tick(16); g.push16(0x7D84); g.pc = 0x3EA9; return;
            }
            0x7D84 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7D85 => {
                g.tick(12); g.set_de(0xA203);
                g.tick(12); g.set_hl(0xA187);
                g.tick(16); g.push16(0x7D8E); g.pc = 0x7DC2; return;
            }
            0x7D8E => {
                g.tick(16); g.push16(0x7D91); g.pc = 0x7D9A; return;
            }
            0x7D91 => {
                g.tick(12); g.set_de(0xA38B);
                g.tick(12); g.set_hl(0xA30F);
                g.tick(16); g.push16(0x7D9A); g.pc = 0x7DC2; return;
            }
            0x7D9A => {
                g.tick(8); g.b = 0x03;
                g.pc = 0x7D9C;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0b_7d9c(g: &mut Gb) {
    loop {
        match g.pc {
            0x7D9C => {
                g.tick(8); g.c = 0x1C;
                g.pc = 0x7D9E;
                if g.should_yield() { return; }
            }
            0x7D9E => {
                g.tick(8); g.push16(g.bc());
                g.tick(4); g.a = g.read8(g.de());
                g.tick(12); g.set_bc(0xFFC9);
                g.tick(16); g.push16(0x7DA6); g.pc = 0x7DDC; return;
            }
            0x7DA6 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(12); g.set_bc(0x0037);
                g.tick(16); g.push16(0x7DB0); g.pc = 0x7DDC; return;
            }
            0x7DB0 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7D9E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7DB4;
                if g.should_yield() { return; }
                continue;
            }
            0x7DB4 => {
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.set_bc(0xFFC8);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7D9C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7DC1;
                if g.should_yield() { return; }
                continue;
            }
            0x7DC1 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7DC2 => {
                g.tick(8); g.a = 0x1C;
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(12); g.set_bc(0xFFFF);
                g.pc = 0x7DC9;
                if g.should_yield() { return; }
            }
            0x7DC9 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(16); g.push16(0x7DD0); g.pc = 0x7DDC; return;
            }
            0x7DD0 => {
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF8B, g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DC9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7DD7;
                if g.should_yield() { return; }
                continue;
            }
            0x7DD7 => {
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7DDC => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.alu_and(0x0F);
                g.tick(12); g.set_hl(0x7DED);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7DE7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7DE6;
                if g.should_yield() { return; }
                continue;
            }
            0x7DE6 => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x7DE7;
                if g.should_yield() { return; }
            }
            0x7DE7 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7DFD => {
                g.tick(12); g.a = g.read8(0xC102);
                g.tick(8); g.alu_and(0x08);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7E22;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E04;
                if g.should_yield() { return; }
                continue;
            }
            0x7E04 => {
                g.tick(8); g.b = 0x45;
                g.tick(8); g.a = 0x1C;
                g.tick(16); g.push16(0x7E0B); g.pc = 0x3EB4; return;
            }
            0x7E0B => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.b = 0x35;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7E1A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E11;
                if g.should_yield() { return; }
                continue;
            }
            0x7E11 => {
                g.tick(12); g.set_hl(0xD5A3);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7E22;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E18;
                if g.should_yield() { return; }
                continue;
            }
            0x7E18 => {
                g.tick(8); g.b = 0x34;
                g.pc = 0x7E1A;
                if g.should_yield() { return; }
            }
            0x7E1A => {
                g.tick(16); g.push16(0x7E1D); g.pc = 0x3C29; return;
            }
            0x7E1D => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x7E21); g.pc = 0x3F3A; return;
            }
            0x7E21 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x7E22;
                if g.should_yield() { return; }
            }
            0x7E22 => {
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

