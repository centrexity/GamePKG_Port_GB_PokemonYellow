// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x04 (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_04_4127(g: &mut Gb) {
    loop {
        match g.pc {
            0x4127 => {
                g.tick(8); g.push16(0x4128); g.pc = 0x0018; return;
            }
            0x4128 => {
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.alu_cp(0xFC);
                g.tick(8); g.push16(0x4131); g.pc = 0x0038; return;
            }
            0x4131 => {
                g.tick(8); g.push16(0x4132); g.pc = 0x0038; return;
            }
            0x4132 => {
                g.tick(8); g.push16(0x4133); g.pc = 0x0038; return;
            }
            0x4133 => {
                g.tick(8); g.push16(0x4134); g.pc = 0x0038; return;
            }
            0x4134 => {
                g.tick(8); g.push16(0x4135); g.pc = 0x0038; return;
            }
            0x4135 => {
                g.tick(8); g.push16(0x4136); g.pc = 0x0038; return;
            }
            0x4136 => {
                g.tick(8); g.push16(0x4137); g.pc = 0x0038; return;
            }
            0x4137 => {
                g.tick(8); g.push16(0x4138); g.pc = 0x0038; return;
            }
            0x4138 => {
                g.tick(8); g.push16(0x4139); g.pc = 0x0038; return;
            }
            0x4139 => {
                g.tick(8); g.alu_cp(0xFF);
                g.tick(8); g.push16(0x413C); g.pc = 0x0038; return;
            }
            0x413C => {
                g.tick(8); g.push16(0x413D); g.pc = 0x0038; return;
            }
            0x413D => {
                g.tick(12); let v_w = g.alu_add_sp(0xFC); g.set_hl(v_w);
                g.tick(12); let v_w = g.alu_add_sp(0xF8); g.set_hl(v_w);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4142;
                if g.should_yield() { return; }
                continue;
            }
            0x4142 => {
                g.tick(8); g.a = g.read8(0xFF90);
                g.tick(8); g.write8(0xFF20, g.a);
                g.tick(8); g.a = g.read8(0xFF90);
                g.tick(8); g.write8(0xFF20, g.a);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x414B;
                if g.should_yield() { return; }
                continue;
            }
            0x414B => {
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x414D;
                if g.should_yield() { return; }
                continue;
            }
            0x414D => {
                g.tick(4);
                g.tick(12); let v_w = g.alu_add_sp(0xF8); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(8); g.push16(0x4167); g.pc = 0x0038; return;
            }
            0x4167 => {
                g.tick(8); g.push16(0x4168); g.pc = 0x0038; return;
            }
            0x4168 => {
                g.tick(12); g.write8(0xFB08, (g.sp & 0xFF) as u8); g.write8(0xFB09, (g.sp >> 8) as u8);
                g.pc = 0x416B;
                return;
            }
            0x430A => {
                g.tick(8); g.a = 0x20;
                g.tick(8); g.e = 0x1E;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.push16(0x4311); g.pc = 0x0038; return;
            }
            0x4311 => {
                g.tick(4); if !g.ime { g.ime_delay = 1; }
                g.tick(8); g.push16(0x4313); g.pc = 0x0038; return;
            }
            0x4313 => {
                g.tick(8); g.sp = g.hl();
                g.tick(8); g.push16(0x4315); g.pc = 0x0038; return;
            }
            0x4315 => {
                g.tick(8); g.sp = g.hl();
                g.tick(8); g.push16(0x4317); g.pc = 0x0038; return;
            }
            0x4317 => {
                g.tick(12); let v_w = g.alu_add_sp(0xFF); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xFBFF);
                g.tick(8); g.push16(0x431D); g.pc = 0x0038; return;
            }
            0x431D => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.alu_cp(0xFE);
                g.tick(8); g.sp = g.hl();
                g.tick(4); g.pc = g.hl(); return;
            }
            0x4EB1 => {
                g.tick(4); let v_t = g.h; g.a = v_t;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4EEC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EB4;
                if g.should_yield() { return; }
                continue;
            }
            0x4EB4 => {
                g.tick(4); g.do_stop(); g.pc = 0x4EB6; return;
            }
            0x4EB6 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.write8(0xFFE0, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.c = 0x0E;
                g.tick(8); g.alu_adc(0xCE);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(8); g.alu_add(0xC6);
                g.tick(8); g.alu_xor(0xEE);
                g.tick(8); g.alu_cp(0xFE);
                g.tick(8); g.alu_sub(0xD6);
                g.tick(8); g.alu_add(0xC6);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x4EEC;
                if g.should_yield() { return; }
            }
            0x4EEC => {
                g.tick(4); g.do_stop(); g.pc = 0x4EEE; return;
            }
            0x4EEE => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x4EF4; return;
            }
            0x4EF4 => {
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
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.a = g.read8(0xFFF0);
                g.tick(12); g.write8(0x0808, (g.sp & 0xFF) as u8); g.write8(0x0809, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x7070, (g.sp & 0xFF) as u8); g.write8(0x7071, (g.sp >> 8) as u8);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.b = 0x06;
                g.tick(8); g.b = 0x06;
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F4E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F2E;
                if g.should_yield() { return; }
                continue;
            }
            0x4F2E => {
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
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(8); g.write8(g.hl(), 0x36);
                g.tick(8); g.write8(g.hl(), 0x36);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.l = v_t;
                g.tick(4); let v_t = g.h; g.l = v_t;
                g.tick(4); let v_t = g.h; g.l = v_t;
                g.tick(4); let v_t = g.h; g.l = v_t;
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x4F4E;
                if g.should_yield() { return; }
            }
            0x4F4E => {
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.b; g.c = v_t;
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
                g.tick(12);
                g.pc = 0x4F78;
                if g.should_yield() { return; }
                continue;
            }
            0x4F78 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F9E;
                    return;
                }
                g.tick(8);
                g.pc = 0x4F7E;
                if g.should_yield() { return; }
                continue;
            }
            0x4F7E => {
                g.tick(12); let v_w = g.alu_add_sp(0xF8); g.set_hl(v_w);
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.h; g.alu_xor(v_t);
                g.tick(4); let v_t = g.h; g.alu_xor(v_t);
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4);
                g.tick(4);
                g.tick(12); let v_w = g.alu_add_sp(0xF8); g.set_hl(v_w);
                g.tick(4); g.do_stop(); g.pc = 0x4F94; return;
            }
            0x4F94 => {
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FBE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F9E;
                return;
            }
            0x4FBE => {
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x4FC1); g.pc = 0x0038; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_04_4fc1(g: &mut Gb) {
    loop {
        match g.pc {
            0x4FC1 => {
                g.tick(8); g.push16(0x4FC2); g.pc = 0x0038; return;
            }
            0x4FC2 => {
                g.tick(8); g.push16(0x4FC3); g.pc = 0x0038; return;
            }
            0x4FC3 => {
                g.tick(8); g.push16(0x4FC4); g.pc = 0x0038; return;
            }
            0x4FC4 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(12);
                g.pc = 0x4FE4;
                if g.should_yield() { return; }
                continue;
            }
            0x4FE4 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x500E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FE6;
                if g.should_yield() { return; }
                continue;
            }
            0x4FE6 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5010;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FE8;
                if g.should_yield() { return; }
                continue;
            }
            0x4FE8 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(12);
                g.pc = 0x500E;
                if g.should_yield() { return; }
                continue;
            }
            0x500E => {
                g.tick(4);
                g.tick(4);
                g.pc = 0x5010;
                if g.should_yield() { return; }
            }
            0x5010 => {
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
                    g.pc = 0x504A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x501A;
                if g.should_yield() { return; }
                continue;
            }
            0x501A => {
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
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
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x505A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x502A;
                if g.should_yield() { return; }
                continue;
            }
            0x502A => {
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); g.do_stop(); g.pc = 0x5030; return;
            }
            0x5030 => {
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
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(4); let v_t = g.h; g.a = v_t;
                if g.flag_z() {
                    g.tick(16); g.push16(0x5041); g.pc = 0xCCCC; return;
                }
                g.tick(12);
                g.pc = 0x5041;
                if g.should_yield() { return; }
                continue;
            }
            0x5041 => {
                if g.flag_z() {
                    g.tick(16); g.push16(0x5044); g.pc = 0x7C7C; return;
                }
                g.tick(12);
                g.pc = 0x5044;
                if g.should_yield() { return; }
                continue;
            }
            0x5044 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(12); let v_w = g.alu_add_sp(0xF8); g.set_hl(v_w);
                g.tick(4);
                g.tick(8); g.push16(0x504A); g.pc = 0x0038; return;
            }
            0x504A => {
                g.tick(4);
                g.tick(8); g.push16(0x504C); g.pc = 0x0038; return;
            }
            0x504C => {
                g.tick(4);
                g.tick(8); g.push16(0x504E); g.pc = 0x0038; return;
            }
            0x504E => {
                g.tick(4); g.op_rra();
                g.tick(8); g.push16(0x5050); g.pc = 0x0038; return;
            }
            0x5050 => {
                g.tick(4); g.do_stop(); g.pc = 0x5052; return;
            }
            0x5052 => {
                g.tick(4); g.do_stop(); g.pc = 0x5054; return;
            }
            0x5054 => {
                g.tick(4); g.do_stop(); g.pc = 0x5056; return;
            }
            0x5056 => {
                g.tick(4); g.do_stop(); g.pc = 0x5058; return;
            }
            0x5058 => {
                g.tick(4);
                g.tick(8); g.push16(0x505A); g.pc = 0x0038; return;
            }
            0x505A => {
                g.tick(4);
                g.tick(8); g.push16(0x505C); g.pc = 0x0038; return;
            }
            0x505C => {
                g.tick(4);
                g.tick(8); g.push16(0x505E); g.pc = 0x0038; return;
            }
            0x505E => {
                g.tick(8); g.push16(0x505F); g.pc = 0x0038; return;
            }
            0x505F => {
                g.tick(8); g.push16(0x5060); g.pc = 0x0038; return;
            }
            0x5060 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x506A); g.pc = 0x0038; return;
            }
            0x506A => {
                g.tick(4);
                g.tick(8); g.push16(0x506C); g.pc = 0x0038; return;
            }
            0x506C => {
                g.tick(4);
                g.tick(8); g.push16(0x506E); g.pc = 0x0038; return;
            }
            0x506E => {
                g.tick(12); let v_w = g.alu_add_sp(0xFF); g.set_hl(v_w);
                g.tick(12); g.write8(0x080F, (g.sp & 0xFF) as u8); g.write8(0x0810, (g.sp >> 8) as u8);
                g.tick(4); g.op_rrca();
                g.tick(12); g.write8(0x080F, (g.sp & 0xFF) as u8); g.write8(0x0810, (g.sp >> 8) as u8);
                g.tick(4); g.op_rrca();
                g.tick(4); g.do_stop(); g.pc = 0x507A; return;
            }
            0x507A => {
                g.tick(4); g.do_stop(); g.pc = 0x507C; return;
            }
            0x507C => {
                g.tick(4); g.do_stop(); g.pc = 0x507E; return;
            }
            0x507E => {
                g.tick(4); g.do_stop(); g.pc = 0x5080; return;
            }
            0x5080 => {
                g.tick(4); g.do_stop(); g.pc = 0x5082; return;
            }
            0x5082 => {
                g.tick(4); g.do_stop(); g.pc = 0x5084; return;
            }
            0x5084 => {
                g.tick(4); g.do_stop(); g.pc = 0x5086; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_04_5086(g: &mut Gb) {
    loop {
        match g.pc {
            0x5086 => {
                g.tick(4); g.do_stop(); g.pc = 0x5088; return;
            }
            0x5088 => {
                g.tick(12); g.write8(0x080F, (g.sp & 0xFF) as u8); g.write8(0x0810, (g.sp >> 8) as u8);
                g.tick(4); g.op_rrca();
                g.tick(12); g.write8(0x080F, (g.sp & 0xFF) as u8); g.write8(0x0810, (g.sp >> 8) as u8);
                g.tick(4); g.op_rrca();
                g.tick(12); g.write8(0x080F, (g.sp & 0xFF) as u8); g.write8(0x0810, (g.sp >> 8) as u8);
                g.tick(4); g.op_rrca();
                g.tick(12); g.write8(0x080F, (g.sp & 0xFF) as u8); g.write8(0x0810, (g.sp >> 8) as u8);
                g.tick(4); g.op_rrca();
                g.tick(4); g.do_stop(); g.pc = 0x509A; return;
            }
            0x509A => {
                g.tick(4); g.do_stop(); g.pc = 0x509C; return;
            }
            0x509C => {
                g.tick(4); g.do_stop(); g.pc = 0x509E; return;
            }
            0x509E => {
                g.tick(4); g.op_rra();
                g.tick(8); g.push16(0x50A0); g.pc = 0x0038; return;
            }
            0x50A0 => {
                g.tick(4); g.op_rra();
                g.tick(8); g.push16(0x50A2); g.pc = 0x0038; return;
            }
            0x50A2 => {
                g.tick(4); g.do_stop(); g.pc = 0x50A4; return;
            }
            0x50A4 => {
                g.tick(4); g.do_stop(); g.pc = 0x50A6; return;
            }
            0x50A6 => {
                g.tick(4); g.do_stop(); g.pc = 0x50A8; return;
            }
            0x50A8 => {
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(16);
                g.pc = 0xC3C3;
                return;
            }
            0x5468 => {
                g.tick(16); g.push16(0x546B); g.pc = 0x3ED7; return;
            }
            0x546B => {
                g.tick(8); g.a = 0x01;
                g.tick(12);
                g.pc = 0x5474;
                if g.should_yield() { return; }
                continue;
            }
            0x546F => {
                g.tick(16); g.push16(0x5472); g.pc = 0x3ED7; return;
            }
            0x5472 => {
                g.tick(8); g.a = 0x02;
                g.pc = 0x5474;
                if g.should_yield() { return; }
            }
            0x5474 => {
                g.tick(12); g.write8(0xCF93, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCF98);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCF99);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x548C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5483;
                if g.should_yield() { return; }
                continue;
            }
            0x5483 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.a = 0x06;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(16);
                g.pc = 0x549D;
                if g.should_yield() { return; }
                continue;
            }
            0x548C => {
                g.tick(12); g.a = g.read8(0xCFB9);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xCFBA);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.a = 0x26;
                g.tick(16); g.push16(0x5499); g.pc = 0x3EB4; return;
            }
            0x5499 => {
                g.tick(8); g.a = 0x06;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x549D;
                if g.should_yield() { return; }
            }
            0x549D => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x54A4); g.pc = 0x10F8; return;
            }
            0x54A4 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.a = g.read8(0xFFFA);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54B0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54AB;
                if g.should_yield() { return; }
                continue;
            }
            0x54AB => {
                g.tick(12); g.set_bc(0x0009);
                g.tick(12);
                g.pc = 0x54B3;
                if g.should_yield() { return; }
                continue;
            }
            0x54B0 => {
                g.tick(12); g.set_bc(0x0015);
                g.pc = 0x54B3;
                if g.should_yield() { return; }
            }
            0x54B3 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_de(0xCF98);
                g.tick(12); g.set_bc(0x0203);
                g.tick(16); g.push16(0x54BD); g.pc = 0x3C5B; return;
            }
            0x54BD => {
                g.tick(8); g.a = 0xF3;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.set_de(0xCFB9);
                g.tick(12); g.set_bc(0x0203);
                g.tick(16); g.push16(0x54C9); g.pc = 0x3C5B; return;
            }
            0x54C9 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x54CC => {
                g.tick(16); g.push16(0x54CF); g.pc = 0x1132; return;
            }
            0x54CF => {
                g.tick(12); g.a = g.read8(0xCC49);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x54EA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54D6;
                if g.should_yield() { return; }
                continue;
            }
            0x54D6 => {
                g.tick(12); g.a = g.read8(0xCF9A);
                g.tick(12); g.write8(0xCFB8, g.a);
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(12); g.set_hl(0xCFA7);
                g.tick(12); g.set_de(0xCFB9);
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x54EA); g.pc = 0x392B; return;
            }
            0x54EA => {
                g.tick(12); g.set_hl(0xD72B);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x33;
                g.pc = 0x54F1;
                if g.should_yield() { return; }
            }
            0x54F1 => {
                g.tick(8); g.write8(0xFF24, g.a);
                g.tick(16); g.push16(0x54F6); g.pc = 0x3DD8; return;
            }
            0x54F6 => {
                g.tick(16); g.push16(0x54F9); g.pc = 0x16DD; return;
            }
            0x54F9 => {
                g.tick(16); g.push16(0x54FC); g.pc = 0x231C; return;
            }
            0x54FC => {
                g.tick(16); g.push16(0x54FF); g.pc = 0x36C3; return;
            }
            0x54FF => {
                g.tick(12); g.set_de(0x4C00);
                g.tick(12); g.set_hl(0x96D0);
                g.tick(12); g.set_bc(0x0403);
                g.tick(16); g.push16(0x550B); g.pc = 0x1636; return;
            }
            0x550B => {
                g.tick(12); g.set_de(0x4C18);
                g.tick(12); g.set_hl(0x9780);
                g.tick(12); g.set_bc(0x0401);
                g.tick(16); g.push16(0x5517); g.pc = 0x1636; return;
            }
            0x5517 => {
                g.tick(12); g.set_de(0x4C30);
                g.tick(12); g.set_hl(0x9760);
                g.tick(12); g.set_bc(0x0402);
                g.tick(16); g.push16(0x5523); g.pc = 0x1636; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_04_5523(g: &mut Gb) {
    loop {
        match g.pc {
            0x5523 => {
                g.tick(12); g.set_de(0x5682);
                g.tick(12); g.set_hl(0x9720);
                g.tick(12); g.set_bc(0x0401);
                g.tick(16); g.push16(0x552F); g.pc = 0x1636; return;
            }
            0x552F => {
                g.tick(8); g.a = g.read8(0xFFD7);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(12); g.set_hl(0xC3C7);
                g.tick(12); g.set_bc(0x060A);
                g.tick(16); g.push16(0x553E); g.pc = 0x566D; return;
            }
            0x553E => {
                g.tick(12); g.set_de(0xFFFA);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.write8(g.hl(), 0xF2);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.write8(g.hl(), 0x74);
                g.tick(12); g.set_hl(0xC467);
                g.tick(12); g.set_bc(0x0806);
                g.tick(16); g.push16(0x5550); g.pc = 0x566D; return;
            }
            0x5550 => {
                g.tick(12); g.set_hl(0xC45E);
                g.tick(12); g.set_de(0x564B);
                g.tick(16); g.push16(0x5559); g.pc = 0x1723; return;
            }
            0x5559 => {
                g.tick(12); g.set_hl(0xC3E7);
                g.tick(8); g.a = 0x5F;
                g.tick(16); g.push16(0x5561); g.pc = 0x3EB4; return;
            }
            0x5561 => {
                g.tick(12); g.set_hl(0xCF24);
                g.tick(16); g.push16(0x5567); g.pc = 0x3E0F; return;
            }
            0x5567 => {
                g.tick(8); g.b = 0x03;
                g.tick(16); g.push16(0x556C); g.pc = 0x3E05; return;
            }
            0x556C => {
                g.tick(12); g.set_hl(0xC428);
                g.tick(12); g.set_de(0xCF9B);
                g.tick(16); g.push16(0x5575); g.pc = 0x12DE; return;
            }
            0x5575 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5580;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5577;
                if g.should_yield() { return; }
                continue;
            }
            0x5577 => {
                g.tick(12); g.set_hl(0xC428);
                g.tick(12); g.set_de(0x566A);
                g.tick(16); g.push16(0x5580); g.pc = 0x1723; return;
            }
            0x5580 => {
                g.tick(12); g.set_hl(0xC421);
                g.tick(12); g.set_de(0x5662);
                g.tick(16); g.push16(0x5589); g.pc = 0x1723; return;
            }
            0x5589 => {
                g.tick(12); g.set_hl(0xC3D6);
                g.tick(16); g.push16(0x558F); g.pc = 0x1303; return;
            }
            0x558F => {
                g.tick(12); g.a = g.read8(0xD0B7);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(8); g.a = 0x3A;
                g.tick(16); g.push16(0x559D); g.pc = 0x3EB4; return;
            }
            0x559D => {
                g.tick(12); g.set_hl(0xC42F);
                g.tick(12); g.set_de(0xD11D);
                g.tick(12); g.set_bc(0x8103);
                g.tick(16); g.push16(0x55A9); g.pc = 0x3C5B; return;
            }
            0x55A9 => {
                g.tick(12); g.set_hl(0xC473);
                g.tick(8); g.a = 0x4B;
                g.tick(16); g.push16(0x55B1); g.pc = 0x3EB4; return;
            }
            0x55B1 => {
                g.tick(12); g.set_hl(0x5643);
                g.tick(16); g.push16(0x55B7); g.pc = 0x5624; return;
            }
            0x55B7 => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_hl(0xC3BD);
                g.tick(16); g.push16(0x55BF); g.pc = 0x1723; return;
            }
            0x55BF => {
                g.tick(12); g.set_hl(0x563B);
                g.tick(16); g.push16(0x55C5); g.pc = 0x5624; return;
            }
            0x55C5 => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_hl(0xC4EC);
                g.tick(16); g.push16(0x55CD); g.pc = 0x1723; return;
            }
            0x55CD => {
                g.tick(12); g.set_hl(0xC4C4);
                g.tick(12); g.set_de(0xCFA3);
                g.tick(12); g.set_bc(0x8205);
                g.tick(16); g.push16(0x55D9); g.pc = 0x3C5B; return;
            }
            0x55D9 => {
                g.tick(8); g.d = 0x00;
                g.tick(16); g.push16(0x55DE); g.pc = 0x568A; return;
            }
            0x55DE => {
                g.tick(16); g.push16(0x55E1); g.pc = 0x3DDB; return;
            }
            0x55E1 => {
                g.tick(16); g.push16(0x55E4); g.pc = 0x3DE0; return;
            }
            0x55E4 => {
                g.tick(12); g.set_hl(0xC3A1);
                g.tick(16); g.push16(0x55EA); g.pc = 0x1144; return;
            }
            0x55EA => {
                g.tick(12); g.a = g.read8(0xCC49);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5617;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55F1;
                if g.should_yield() { return; }
                continue;
            }
            0x55F1 => {
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5601;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55F5;
                if g.should_yield() { return; }
                continue;
            }
            0x55F5 => {
                g.tick(12); g.set_hl(0x4E18);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x55FD); g.pc = 0x3E84; return;
            }
            0x55FD => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5617;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55FF;
                if g.should_yield() { return; }
                continue;
            }
            0x55FF => {
                g.tick(12);
                g.pc = 0x560B;
                if g.should_yield() { return; }
                continue;
            }
            0x5601 => {
                g.tick(12); g.set_hl(0x4E0D);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x5609); g.pc = 0x3E84; return;
            }
            0x5609 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5617;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x560B;
                if g.should_yield() { return; }
                continue;
            }
            0x560B => {
                g.tick(8); g.e = 0x10;
                g.tick(12); g.set_hl(0x4000);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x5615); g.pc = 0x3E84; return;
            }
            0x5615 => {
                g.tick(12);
                g.pc = 0x561D;
                if g.should_yield() { return; }
                continue;
            }
            0x5617 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(16); g.push16(0x561D); g.pc = 0x118B; return;
            }
            0x561D => {
                g.tick(16); g.push16(0x5620); g.pc = 0x3852; return;
            }
            0x5620 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_04_5624(g: &mut Gb) {
    loop {
        match g.pc {
            0x5624 => {
                g.tick(12); g.a = g.read8(0xCC49);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xCC49);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5635;
                if g.should_yield() { return; }
                continue;
            }
            0x5635 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16);
                g.pc = 0x3A6A;
                return;
            }
            0x566D => {
                g.tick(12); g.set_de(0x0014);
                g.pc = 0x5670;
                if g.should_yield() { return; }
            }
            0x5670 => {
                g.tick(8); g.write8(g.hl(), 0x78);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5670;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5676;
                if g.should_yield() { return; }
                continue;
            }
            0x5676 => {
                g.tick(8); g.write8(g.hl(), 0x77);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.pc = 0x5679;
                if g.should_yield() { return; }
            }
            0x5679 => {
                g.tick(8); g.write8(g.hl(), 0x76);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5679;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x567F;
                if g.should_yield() { return; }
                continue;
            }
            0x567F => {
                g.tick(8); g.write8(g.hl(), 0x6F);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x568A => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x569F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x568E;
                if g.should_yield() { return; }
                continue;
            }
            0x568E => {
                g.tick(12); g.set_hl(0xC440);
                g.tick(12); g.set_bc(0x0808);
                g.tick(16); g.push16(0x5697); g.pc = 0x16F0; return;
            }
            0x5697 => {
                g.tick(12); g.set_hl(0xC455);
                g.tick(12); g.set_bc(0x0019);
                g.tick(12);
                g.pc = 0x56AE;
                if g.should_yield() { return; }
                continue;
            }
            0x569F => {
                g.tick(12); g.set_hl(0xC3D1);
                g.tick(12); g.set_bc(0x0809);
                g.tick(16); g.push16(0x56A8); g.pc = 0x16F0; return;
            }
            0x56A8 => {
                g.tick(12); g.set_hl(0xC3E7);
                g.tick(12); g.set_bc(0x0018);
                g.pc = 0x56AE;
                if g.should_yield() { return; }
            }
            0x56AE => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_de(0x56DE);
                g.tick(16); g.push16(0x56B6); g.pc = 0x1723; return;
            }
            0x56B6 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_de(0xCFBB);
                g.tick(12); g.set_bc(0x0203);
                g.tick(16); g.push16(0x56C2); g.pc = 0x56D4; return;
            }
            0x56C2 => {
                g.tick(12); g.set_de(0xCFBD);
                g.tick(16); g.push16(0x56C8); g.pc = 0x56D4; return;
            }
            0x56C8 => {
                g.tick(12); g.set_de(0xCFBF);
                g.tick(16); g.push16(0x56CE); g.pc = 0x56D4; return;
            }
            0x56CE => {
                g.tick(12); g.set_de(0xCFC1);
                g.tick(16);
                g.pc = 0x3C5B;
                return;
            }
            0x56D4 => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x56D8); g.pc = 0x3C5B; return;
            }
            0x56D8 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0x0028);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56FB => {
                g.tick(8); g.a = g.read8(0xFFD7);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_bc(0x0005);
                g.tick(12); g.set_hl(0xD0DB);
                g.tick(16); g.push16(0x570C); g.pc = 0x166E; return;
            }
            0x570C => {
                g.tick(12); g.set_hl(0xCF9F);
                g.tick(12); g.set_de(0xD0DB);
                g.tick(12); g.set_bc(0x0004);
                g.tick(16); g.push16(0x5718); g.pc = 0x00B1; return;
            }
            0x5718 => {
                g.tick(12); g.set_hl(0x5B06);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x5720); g.pc = 0x3E84; return;
            }
            0x5720 => {
                g.tick(12); g.set_hl(0xC3D1);
                g.tick(12); g.set_bc(0x050A);
                g.tick(16); g.push16(0x5729); g.pc = 0x1692; return;
            }
            0x5729 => {
                g.tick(12); g.set_hl(0xC3EF);
                g.tick(8); g.write8(g.hl(), 0x78);
                g.tick(12); g.set_hl(0xC440);
                g.tick(12); g.set_bc(0x0812);
                g.tick(16); g.push16(0x5737); g.pc = 0x16F0; return;
            }
            0x5737 => {
                g.tick(12); g.set_hl(0xC456);
                g.tick(12); g.set_de(0xD0E0);
                g.tick(16); g.push16(0x5740); g.pc = 0x1723; return;
            }
            0x5740 => {
                g.tick(12); g.a = g.read8(0xCD6C);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.a = 0x04;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0xC473);
                g.tick(12); g.set_de(0x0028);
                g.tick(8); g.a = 0x72;
                g.tick(16); g.push16(0x5754); g.pc = 0x586E; return;
            }
            0x5754 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x575E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5758;
                if g.should_yield() { return; }
                continue;
            }
            0x5758 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.a = 0xE3;
                g.tick(16); g.push16(0x575E); g.pc = 0x586E; return;
            }
            0x575E => {
                g.tick(12); g.set_hl(0xCF9F);
                g.tick(12); g.set_de(0xC476);
                g.tick(8); g.b = 0x00;
                g.pc = 0x5766;
                if g.should_yield() { return; }
            }
            0x5766 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57B4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x576A;
                if g.should_yield() { return; }
                continue;
            }
            0x576A => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0xCC26);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x65BB);
                g.tick(8); g.b = 0x03;
                g.tick(16); g.push16(0x577D); g.pc = 0x3E84; return;
            }
            0x577D => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x0014);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x3F);
                g.tick(12); g.write8(0xCD71, g.a);
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_de(0xCD71);
                g.tick(12); g.set_bc(0x0102);
                g.tick(16); g.push16(0x5799); g.pc = 0x3C5B; return;
            }
            0x5799 => {
                g.tick(8); g.a = 0xF3;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.set_de(0xD11D);
                g.tick(12); g.set_bc(0x0102);
                g.tick(16); g.push16(0x57A5); g.pc = 0x3C5B; return;
            }
            0x57A5 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0x0028);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5766;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57B4;
                if g.should_yield() { return; }
                continue;
            }
            0x57B4 => {
                g.tick(12); g.set_hl(0xC3E5);
                g.tick(12); g.set_de(0x5852);
                g.tick(16); g.push16(0x57BD); g.pc = 0x1723; return;
            }
            0x57BD => {
                g.tick(12); g.a = g.read8(0xCFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.alu_cp(0x64);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57C9;
                    return;
                }
                g.tick(8);
                g.pc = 0x57C5;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_04_57c5(g: &mut Gb) {
    loop {
        match g.pc {
            0x57C5 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCFB8, g.a);
                g.pc = 0x57C9;
                if g.should_yield() { return; }
            }
            0x57C9 => {
                g.tick(12); g.set_hl(0xC426);
                g.tick(8); g.write8(g.hl(), 0x70);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(16); g.push16(0x57D3); g.pc = 0x1303; return;
            }
            0x57D3 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCFB8, g.a);
                g.tick(12); g.set_de(0xCFA5);
                g.tick(12); g.set_hl(0xC3FC);
                g.tick(12); g.set_bc(0x0307);
                g.tick(16); g.push16(0x57E3); g.pc = 0x3C5B; return;
            }
            0x57E3 => {
                g.tick(16); g.push16(0x57E6); g.pc = 0x5829; return;
            }
            0x57E6 => {
                g.tick(12); g.set_de(0xCFA5);
                g.tick(12); g.set_hl(0xC41F);
                g.tick(12); g.set_bc(0x0307);
                g.tick(16); g.push16(0x57F2); g.pc = 0x3C5B; return;
            }
            0x57F2 => {
                g.tick(12); g.set_hl(0xC3A9);
                g.tick(16); g.push16(0x57F8); g.pc = 0x5866; return;
            }
            0x57F8 => {
                g.tick(12); g.set_hl(0xC3BD);
                g.tick(16); g.push16(0x57FE); g.pc = 0x5866; return;
            }
            0x57FE => {
                g.tick(12); g.a = g.read8(0xD0B7);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x5807); g.pc = 0x2E93; return;
            }
            0x5807 => {
                g.tick(12); g.set_hl(0xC3BD);
                g.tick(16); g.push16(0x580D); g.pc = 0x1723; return;
            }
            0x580D => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x5814); g.pc = 0x3DDB; return;
            }
            0x5814 => {
                g.tick(16); g.push16(0x5817); g.pc = 0x3852; return;
            }
            0x5817 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(12); g.set_hl(0xD72B);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x77;
                g.tick(8); g.write8(0xFF24, g.a);
                g.tick(16); g.push16(0x5826); g.pc = 0x3DF2; return;
            }
            0x5826 => {
                g.tick(16);
                g.pc = 0x16DD;
                return;
            }
            0x5829 => {
                g.tick(12); g.a = g.read8(0xCFB8);
                g.tick(8); g.alu_cp(0x64);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x584A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5830;
                if g.should_yield() { return; }
                continue;
            }
            0x5830 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_hl(0x4DC0);
                g.tick(8); g.b = 0x16;
                g.tick(16); g.push16(0x583A); g.pc = 0x3E84; return;
            }
            0x583A => {
                g.tick(12); g.set_hl(0xCFA7);
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sbc(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sbc(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x584A => {
                g.tick(12); g.set_hl(0xCFA5);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5866 => {
                g.tick(12); g.set_bc(0x000A);
                g.tick(8); g.a = 0x7F;
                g.tick(16);
                g.pc = 0x166E;
                return;
            }
            0x586E => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x586E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5874;
                if g.should_yield() { return; }
                continue;
            }
            0x5874 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5875 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x587B); g.pc = 0x16DD; return;
            }
            0x587B => {
                g.tick(16); g.push16(0x587E); g.pc = 0x231C; return;
            }
            0x587E => {
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x581E);
                g.tick(16); g.push16(0x5886); g.pc = 0x3E84; return;
            }
            0x5886 => {
                g.tick(12); g.a = g.read8(0xD07C);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x59D3;
                    return;
                }
                g.tick(12);
                g.pc = 0x588E;
                if g.should_yield() { return; }
                continue;
            }
            0x588E => {
                g.tick(16); g.push16(0x5891); g.pc = 0x5E98; return;
            }
            0x5891 => {
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x617F);
                g.tick(16); g.push16(0x5899); g.pc = 0x3E84; return;
            }
            0x5899 => {
                g.tick(12); g.set_hl(0xC3A3);
                g.tick(12); g.set_de(0xD163);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(12); g.write8(0xCF2C, g.a);
                g.pc = 0x58A6;
                if g.should_yield() { return; }
            }
            0x58A6 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x59CE;
                    return;
                }
                g.tick(12);
                g.pc = 0x58AC;
                if g.should_yield() { return; }
                continue;
            }
            0x58AC => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(16); g.push16(0x58B7); g.pc = 0x139A; return;
            }
            0x58B7 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x58BB); g.pc = 0x1723; return;
            }
            0x58BB => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0x4E18);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x58C8); g.pc = 0x3E84; return;
            }
            0x58C8 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x58D3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58CA;
                if g.should_yield() { return; }
                continue;
            }
            0x58CA => {
                g.tick(16); g.push16(0x58CD); g.pc = 0x154A; return;
            }
            0x58CD => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58D3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58CF;
                if g.should_yield() { return; }
                continue;
            }
            0x58CF => {
                g.tick(8); g.a = 0xFF;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.pc = 0x58D3;
                if g.should_yield() { return; }
            }
            0x58D3 => {
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x5901);
                g.tick(16); g.push16(0x58DB); g.pc = 0x3E84; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_04_58db(g: &mut Gb) {
    loop {
        match g.pc {
            0x58DB => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x58E4); g.pc = 0x1132; return;
            }
            0x58E4 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCC35);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58FC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58EC;
                if g.should_yield() { return; }
                continue;
            }
            0x58EC => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58FC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58F4;
                if g.should_yield() { return; }
                continue;
            }
            0x58F4 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.a = 0xEC;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x58FC;
                if g.should_yield() { return; }
            }
            0x58FC => {
                g.tick(12); g.a = g.read8(0xD07C);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x592F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5903;
                if g.should_yield() { return; }
                continue;
            }
            0x5903 => {
                g.tick(8); g.alu_cp(0x05);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x596A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5907;
                if g.should_yield() { return; }
                continue;
            }
            0x5907 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x000E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_de(0xCF9B);
                g.tick(16); g.push16(0x5912); g.pc = 0x12DE; return;
            }
            0x5912 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x0015);
                g.tick(8); g.a = g.read8(0xFFFA);
                g.tick(8);
                g.a = g.a | 0x01;
                g.tick(8); g.write8(0xFFFA, g.a);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.a = 0x60;
                g.tick(16); g.push16(0x5923); g.pc = 0x3EB4; return;
            }
            0x5923 => {
                g.tick(8); g.a = g.read8(0xFFFA);
                g.tick(8);
                g.a = g.a & 0xFE;
                g.tick(8); g.write8(0xFFFA, g.a);
                g.tick(16); g.push16(0x592C); g.pc = 0x5A80; return;
            }
            0x592C => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x5949;
                if g.should_yield() { return; }
                continue;
            }
            0x592F => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = 0x43;
                g.tick(16); g.push16(0x5935); g.pc = 0x3EB4; return;
            }
            0x5935 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0x595C);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5940;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x593D;
                if g.should_yield() { return; }
                continue;
            }
            0x593D => {
                g.tick(12); g.set_de(0x5961);
                g.pc = 0x5940;
                if g.should_yield() { return; }
            }
            0x5940 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x001D);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(16); g.push16(0x5948); g.pc = 0x1723; return;
            }
            0x5948 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x5949;
                if g.should_yield() { return; }
            }
            0x5949 => {
                g.tick(12); g.set_bc(0x000A);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(16); g.push16(0x5950); g.pc = 0x1303; return;
            }
            0x5950 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.set_bc(0x0028);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(16);
                g.pc = 0x58A6;
                return;
            }
            0x596A => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x71E5);
                g.tick(8); g.b = 0x00;
                g.tick(12); g.a = g.read8(0xCF97);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8);
                let v_r = g.cb_rl(g.b); g.b = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_de(0xCD6D);
                g.tick(8); g.a = 0x0E;
                g.tick(12); g.set_bc(0x0002);
                g.tick(16); g.push16(0x5984); g.pc = 0x009D; return;
            }
            0x5984 => {
                g.tick(12); g.set_hl(0xCD6D);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.set_de(0xCD6D);
                g.tick(8); g.a = 0x0E;
                g.tick(12); g.set_bc(0x000D);
                g.tick(16); g.push16(0x5995); g.pc = 0x009D; return;
            }
            0x5995 => {
                g.tick(12); g.set_hl(0xCD6D);
                g.tick(12); g.set_de(0x59C5);
                g.pc = 0x599B;
                if g.should_yield() { return; }
            }
            0x599B => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59B4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x599F;
                if g.should_yield() { return; }
                continue;
            }
            0x599F => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x599B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59A5;
                if g.should_yield() { return; }
                continue;
            }
            0x59A5 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(12); g.a = g.read8(0xD155);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x599B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59B1;
                if g.should_yield() { return; }
                continue;
            }
            0x59B1 => {
                g.tick(12); g.set_de(0x59C0);
                g.pc = 0x59B4;
                if g.should_yield() { return; }
            }
            0x59B4 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x001D);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(16); g.push16(0x59BD); g.pc = 0x1723; return;
            }
            0x59BD => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x5949;
                if g.should_yield() { return; }
                continue;
            }
            0x59CE => {
                g.tick(8); g.b = 0x0A;
                g.tick(16); g.push16(0x59D3); g.pc = 0x3E05; return;
            }
            0x59D3 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.hl());
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD07C);
                g.tick(8); g.alu_cp(0xF0);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x59FD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59E2;
                if g.should_yield() { return; }
                continue;
            }
            0x59E2 => {
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(12); g.set_hl(0x5A2C);
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(16); g.push16(0x59F0); g.pc = 0x3C36; return;
            }
            0x59F0 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x59FA); g.pc = 0x3DDB; return;
            }
            0x59FA => {
                g.tick(16);
                g.pc = 0x3DE0;
                return;
            }
            0x59FD => {
                g.tick(8); g.alu_and(0x0F);
                g.tick(12); g.set_hl(0x5A1A);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCF06);
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(16); g.push16(0x5A14); g.pc = 0x139A; return;
            }
            0x5A14 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x5A18); g.pc = 0x3C36; return;
            }
            0x5A18 => {
                g.tick(12);
                g.pc = 0x59F0;
                if g.should_yield() { return; }
                continue;
            }
            0x5A80 => {
                g.tick(12); g.set_hl(0xCF1E);
                g.tick(12); g.a = g.read8(0xCF2C);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(16); g.push16(0x5A8D); g.pc = 0x3E0F; return;
            }
            0x5A8D => {
                g.tick(8); g.b = 0xFC;
                g.tick(16); g.push16(0x5A92); g.pc = 0x3E05; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_04_5a92(g: &mut Gb) {
    loop {
        match g.pc {
            0x5A92 => {
                g.tick(12); g.set_hl(0xCF2C);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5C22 => {
                g.tick(8); g.a = 0x29;
                g.tick(16); g.push16(0x5C27); g.pc = 0x3EB4; return;
            }
            0x5C27 => {
                g.tick(16); g.push16(0x5C2A); g.pc = 0x36F8; return;
            }
            0x5C2A => {
                g.tick(16); g.push16(0x5C2D); g.pc = 0x3DDB; return;
            }
            0x5C2D => {
                g.tick(16); g.push16(0x5C30); g.pc = 0x1E6F; return;
            }
            0x5C30 => {
                g.tick(16); g.push16(0x5C33); g.pc = 0x231C; return;
            }
            0x5C33 => {
                g.tick(16);
                g.pc = 0x29E1;
                return;
            }
            0x5C36 => {
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x29E1;
                    return;
                }
                g.tick(12);
                g.pc = 0x5C3D;
                if g.should_yield() { return; }
                continue;
            }
            0x5C3D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16); g.push16(0x5C4A); g.pc = 0x11C8; return;
            }
            0x5C4A => {
                g.tick(12);
                g.pc = 0x5C56;
                if g.should_yield() { return; }
                continue;
            }
            0x5C4C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(16); g.push16(0x5C56); g.pc = 0x11DD; return;
            }
            0x5C56 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5C64;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C58;
                if g.should_yield() { return; }
                continue;
            }
            0x5C58 => {
                g.tick(16); g.push16(0x5C5B); g.pc = 0x3DD8; return;
            }
            0x5C5B => {
                g.tick(16); g.push16(0x5C5E); g.pc = 0x3DC2; return;
            }
            0x5C5E => {
                g.tick(16); g.push16(0x5C61); g.pc = 0x1E6F; return;
            }
            0x5C61 => {
                g.tick(16);
                g.pc = 0x29E1;
                return;
            }
            0x5C64 => {
                g.tick(16); g.push16(0x5C67); g.pc = 0x370F; return;
            }
            0x5C67 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x5C6F); g.pc = 0x3010; return;
            }
            0x5C6F => {
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(12); g.set_bc(0x020C);
                g.tick(8); g.e = 0x05;
                g.pc = 0x5C77;
                if g.should_yield() { return; }
            }
            0x5C77 => {
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C83;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C7A;
                if g.should_yield() { return; }
                continue;
            }
            0x5C7A => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C83;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C7E;
                if g.should_yield() { return; }
                continue;
            }
            0x5C7E => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(12);
                g.pc = 0x5C77;
                if g.should_yield() { return; }
                continue;
            }
            0x5C83 => {
                g.tick(12); g.set_hl(0xCC24);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFFFB);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x03;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5C98); g.pc = 0x3AAB; return;
            }
            0x5C98 => {
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x5C9C); g.pc = 0x371B; return;
            }
            0x5C9C => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5C4C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5CA2;
                if g.should_yield() { return; }
                continue;
            }
            0x5CA2 => {
                g.tick(12); g.a = g.read8(0xCC28);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5C58;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5CAD;
                if g.should_yield() { return; }
                continue;
            }
            0x5CAD => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5CC0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5CB1;
                if g.should_yield() { return; }
                continue;
            }
            0x5CB1 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5CD6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5CB6;
                if g.should_yield() { return; }
                continue;
            }
            0x5CB6 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(16);
                g.pc = 0x5CED;
                return;
            }
            0x5CC0 => {
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5C36;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5CC8;
                if g.should_yield() { return; }
                continue;
            }
            0x5CC8 => {
                g.tick(16); g.push16(0x5CCB); g.pc = 0x6205; return;
            }
            0x5CCB => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(16); g.push16(0x5CD3); g.pc = 0x11DD; return;
            }
            0x5CD3 => {
                g.tick(16);
                g.pc = 0x5C56;
                if g.should_yield() { return; }
                continue;
            }
            0x5CD6 => {
                g.tick(16); g.push16(0x5CD9); g.pc = 0x0082; return;
            }
            0x5CD9 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(8); g.a = 0x36;
                g.tick(16); g.push16(0x5CE2); g.pc = 0x3EB4; return;
            }
            0x5CE2 => {
                g.tick(8); g.a = 0x37;
                g.tick(16); g.push16(0x5CE7); g.pc = 0x3EB4; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

