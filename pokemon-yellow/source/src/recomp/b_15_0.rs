// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x15 (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_15_47cc(g: &mut Gb) {
    loop {
        match g.pc {
            0x47CC => {
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(4); g.a = g.read8(g.de());
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4803;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x47D7;
                if g.should_yield() { return; }
                continue;
            }
            0x47D7 => {
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.l; g.c = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4806;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x47DD;
                if g.should_yield() { return; }
                continue;
            }
            0x47DD => {
                g.tick(12); g.sp = 0x3131;
                g.tick(12); g.sp = 0x3131;
                g.tick(12); g.sp = 0x2928;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.a = g.read8(g.bc());
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4821;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x47F5;
                if g.should_yield() { return; }
                continue;
            }
            0x47F5 => {
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.l; g.c = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4827;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x47FB;
                if g.should_yield() { return; }
                continue;
            }
            0x47FB => {
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.pc = 0x4803;
                if g.should_yield() { return; }
            }
            0x4803 => {
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.pc = 0x4806;
                if g.should_yield() { return; }
            }
            0x4806 => {
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.e = 0x93;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.op_rla();
                g.tick(8); g.c = 0x49;
                g.pc = 0x4821;
                if g.should_yield() { return; }
            }
            0x4821 => {
                g.tick(8); g.push16(0x4822); g.pc = 0x0038; return;
            }
            0x4822 => {
                g.tick(8); g.alu_add(0x0A);
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.e; g.l = v_t;
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4827;
                if g.should_yield() { return; }
                continue;
            }
            0x4827 => {
                g.tick(4);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x2119;
                    return;
                }
                g.tick(12);
                g.pc = 0x482B;
                if g.should_yield() { return; }
                continue;
            }
            0x482B => {
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(8); g.push16(0x482E); g.pc = 0x0000; return;
            }
            0x482E => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(8); g.push16(0x4834); g.pc = 0x0000; return;
            }
            0x4834 => {
                g.tick(8); g.write8(g.hl(), 0x48);
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); g.op_rrca();
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(12); g.set_hl(0x0B0C);
                g.tick(4); g.op_rra();
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.op_rlca();
                g.tick(8); g.c = 0x35;
                g.tick(8); g.push16(0x4847); g.pc = 0x0038; return;
            }
            0x525F => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5265;
                if g.should_yield() { return; }
                continue;
            }
            0x5265 => {
                g.tick(16); g.push16(0x5268); g.pc = 0x547B; return;
            }
            0x5268 => {
                g.tick(12); g.set_hl(0xD16A);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF91, g.a);
                g.pc = 0x526F;
                if g.should_yield() { return; }
            }
            0x526F => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5445;
                    return;
                }
                g.tick(12);
                g.pc = 0x5275;
                if g.should_yield() { return; }
                continue;
            }
            0x5275 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD057);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x02;
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x5284); g.pc = 0x3EB4; return;
            }
            0x5284 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5445;
                    return;
                }
                g.tick(12);
                g.pc = 0x528A;
                if g.should_yield() { return; }
                continue;
            }
            0x528A => {
                g.tick(12); g.set_de(0x0010);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_hl(0xD001);
                g.tick(8); g.c = 0x05;
                g.pc = 0x5295;
                if g.should_yield() { return; }
            }
            0x5295 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x52A9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x529C;
                if g.should_yield() { return; }
                continue;
            }
            0x529C => {
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52A5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52A1;
                if g.should_yield() { return; }
                continue;
            }
            0x52A1 => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12);
                g.pc = 0x52A9;
                if g.should_yield() { return; }
                continue;
            }
            0x52A5 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.pc = 0x52A9;
                if g.should_yield() { return; }
            }
            0x52A9 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52B0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52AC;
                if g.should_yield() { return; }
                continue;
            }
            0x52AC => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12);
                g.pc = 0x5295;
                if g.should_yield() { return; }
                continue;
            }
            0x52B0 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(12); g.a = g.read8(0xD007);
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(12); g.a = g.read8(0xCFF2);
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x52C2); g.pc = 0x38A5; return;
            }
            0x52C2 => {
                g.tick(8); g.a = 0x07;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x52CB); g.pc = 0x38B2; return;
            }
            0x52CB => {
                g.tick(12); g.set_hl(0xFFF2);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD358);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52E0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52D7;
                if g.should_yield() { return; }
                continue;
            }
            0x52D7 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(12); g.a = g.read8(0xD359);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                g.tick(8); g.a = 0x00;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52E5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52E0;
                if g.should_yield() { return; }
                continue;
            }
            0x52E0 => {
                g.tick(16); g.push16(0x52E3); g.pc = 0x54AE; return;
            }
            0x52E3 => {
                g.tick(8); g.a = 0x01;
                g.pc = 0x52E5;
                if g.should_yield() { return; }
            }
            0x52E5 => {
                g.tick(12); g.write8(0xCF4C, g.a);
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(16); g.push16(0x52EF); g.pc = 0x54AE; return;
                }
                g.tick(12);
                g.pc = 0x52EF;
                if g.should_yield() { return; }
                continue;
            }
            0x52EF => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(12); g.write8(0xCF4B, g.a);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(12); g.write8(0xCF4A, g.a);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5307;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5304;
                if g.should_yield() { return; }
                continue;
            }
            0x5304 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x5307;
                if g.should_yield() { return; }
            }
            0x5307 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xD163);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(16); g.push16(0x531A); g.pc = 0x132F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_15_531a(g: &mut Gb) {
    loop {
        match g.pc {
            0x531A => {
                g.tick(8); g.d = 0x64;
                g.tick(12); g.set_hl(0x4DC0);
                g.tick(8); g.b = 0x16;
                g.tick(16); g.push16(0x5324); g.pc = 0x3E84; return;
            }
            0x5324 => {
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x533D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5336;
                if g.should_yield() { return; }
                continue;
            }
            0x5336 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.pc = 0x533D;
                if g.should_yield() { return; }
            }
            0x533D => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(16); g.push16(0x5347); g.pc = 0x139A; return;
            }
            0x5347 => {
                g.tick(12); g.set_hl(0x54C6);
                g.tick(16); g.push16(0x534D); g.pc = 0x3C36; return;
            }
            0x534D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(16); g.push16(0x5354); g.pc = 0x1132; return;
            }
            0x5354 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0013);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.b = 0x16;
                g.tick(12); g.set_hl(0x4D99);
                g.tick(16); g.push16(0x5362); g.pc = 0x3E84; return;
            }
            0x5362 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5445;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5368;
                if g.should_yield() { return; }
                continue;
            }
            0x5368 => {
                g.tick(12); g.a = g.read8(0xD126);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_bc(0xFFDF);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x5380); g.pc = 0x132F; return;
            }
            0x5380 => {
                g.tick(12); g.set_bc(0x0023);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_bc(0xFFEE);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x5394); g.pc = 0x392B; return;
            }
            0x5394 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_de(0xFFE0);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53FC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53B0;
                if g.should_yield() { return; }
                continue;
            }
            0x53B0 => {
                g.tick(12); g.set_de(0xD014);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.set_bc(0x001F);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_de(0xD021);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x53C6); g.pc = 0x00B1; return;
            }
            0x53C6 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xD063);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53D7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53CE;
                if g.should_yield() { return; }
                continue;
            }
            0x53CE => {
                g.tick(12); g.set_de(0xCD0F);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x53D7); g.pc = 0x00B1; return;
            }
            0x53D7 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.set_hl(0x6F25);
                g.tick(16); g.push16(0x53E1); g.pc = 0x54C1; return;
            }
            0x53E1 => {
                g.tick(12); g.set_hl(0x6EA6);
                g.tick(16); g.push16(0x53E7); g.pc = 0x54C1; return;
            }
            0x53E7 => {
                g.tick(12); g.set_hl(0x6FA5);
                g.tick(16); g.push16(0x53ED); g.pc = 0x54C1; return;
            }
            0x53ED => {
                g.tick(12); g.set_hl(0x4E25);
                g.tick(16); g.push16(0x53F3); g.pc = 0x54C1; return;
            }
            0x53F3 => {
                g.tick(12); g.set_hl(0x7020);
                g.tick(16); g.push16(0x53F9); g.pc = 0x54C1; return;
            }
            0x53F9 => {
                g.tick(16); g.push16(0x53FC); g.pc = 0x370F; return;
            }
            0x53FC => {
                g.tick(12); g.set_hl(0x430A);
                g.tick(8); g.b = 0x3D;
                g.tick(8); g.d = 0x01;
                g.tick(16); g.push16(0x5406); g.pc = 0x3E84; return;
            }
            0x5406 => {
                g.tick(12); g.set_hl(0x54F1);
                g.tick(16); g.push16(0x540C); g.pc = 0x3C36; return;
            }
            0x540C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(16); g.push16(0x5413); g.pc = 0x1132; return;
            }
            0x5413 => {
                g.tick(8); g.d = 0x01;
                g.tick(12); g.set_hl(0x568A);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x541D); g.pc = 0x3E84; return;
            }
            0x541D => {
                g.tick(16); g.push16(0x5420); g.pc = 0x3852; return;
            }
            0x5420 => {
                g.tick(16); g.push16(0x5423); g.pc = 0x371B; return;
            }
            0x5423 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(12); g.a = g.read8(0xD0B4);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.a = 0x1A;
                g.tick(16); g.push16(0x5432); g.pc = 0x3EB4; return;
            }
            0x5432 => {
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x5440); g.pc = 0x3EB4; return;
            }
            0x5440 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD126, g.a);
                g.pc = 0x5445;
                if g.should_yield() { return; }
            }
            0x5445 => {
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x545F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5450;
                if g.should_yield() { return; }
                continue;
            }
            0x5450 => {
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_bc(0x002C);
                g.tick(12); g.set_hl(0xD16A);
                g.tick(16); g.push16(0x545C); g.pc = 0x3A74; return;
            }
            0x545C => {
                g.tick(16);
                g.pc = 0x526F;
                return;
            }
            0x545F => {
                g.tick(12); g.set_hl(0xD057);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x5470); g.pc = 0x3EB4; return;
            }
            0x5470 => {
                g.tick(12); g.set_hl(0xCCF5);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = 0x10;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x547B => {
                g.tick(12); g.a = g.read8(0xD057);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.c = 0x08;
                g.tick(8); g.d = 0x00;
                g.pc = 0x5484;
                if g.should_yield() { return; }
            }
            0x5484 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5484;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x548C;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_15_548c(g: &mut Gb) {
    loop {
        match g.pc {
            0x548C => {
                g.tick(8); g.alu_cp(0x02);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x548F;
                if g.should_yield() { return; }
                continue;
            }
            0x548F => {
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.set_hl(0xD001);
                g.tick(8); g.c = 0x07;
                g.pc = 0x5497;
                if g.should_yield() { return; }
            }
            0x5497 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF95, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.b = 0x02;
                g.tick(16); g.push16(0x54A7); g.pc = 0x38B2; return;
            }
            0x54A7 => {
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5497;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54AD;
                if g.should_yield() { return; }
                continue;
            }
            0x54AD => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x54AE => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.c); g.c = v_r;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x54C1 => {
                g.tick(8); g.b = 0x0F;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x54CB => {
                g.tick(12); g.a = g.read8(0xCC5B);
                g.tick(12); g.set_hl(0x54DF);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x54D3;
                if g.should_yield() { return; }
                continue;
            }
            0x54D3 => {
                g.tick(12); g.set_hl(0x54EC);
                g.tick(12); g.a = g.read8(0xCF4C);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x54DB;
                if g.should_yield() { return; }
                continue;
            }
            0x54DB => {
                g.tick(12); g.set_hl(0x54E8);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x54F7 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x550C => {
                g.tick(16); g.push16(0x550F); g.pc = 0x3C29; return;
            }
            0x550F => {
                g.tick(12); g.set_hl(0x5539);
                g.tick(12); g.set_de(0x551F);
                g.tick(12); g.a = g.read8(0xD5F7);
                g.tick(16); g.push16(0x551B); g.pc = 0x30FC; return;
            }
            0x551B => {
                g.tick(12); g.write8(0xD5F7, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x55A0 => {
                g.tick(12); g.set_hl(0x5539);
                g.tick(16); g.push16(0x55A6); g.pc = 0x3168; return;
            }
            0x55A6 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x55B9 => {
                g.tick(12); g.set_hl(0x5545);
                g.tick(16); g.push16(0x55BF); g.pc = 0x3168; return;
            }
            0x55BF => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x55D2 => {
                g.tick(12); g.set_hl(0x5551);
                g.tick(16); g.push16(0x55D8); g.pc = 0x3168; return;
            }
            0x55D8 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x55EB => {
                g.tick(12); g.set_hl(0x555D);
                g.tick(16); g.push16(0x55F1); g.pc = 0x3168; return;
            }
            0x55F1 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5604 => {
                g.tick(12); g.set_hl(0x5569);
                g.tick(16); g.push16(0x560A); g.pc = 0x3168; return;
            }
            0x560A => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x561D => {
                g.tick(12); g.set_hl(0x5575);
                g.tick(16); g.push16(0x5623); g.pc = 0x3168; return;
            }
            0x5623 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5636 => {
                g.tick(12); g.set_hl(0x5581);
                g.tick(16); g.push16(0x563C); g.pc = 0x3168; return;
            }
            0x563C => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x564F => {
                g.tick(12); g.set_hl(0x558D);
                g.tick(16); g.push16(0x5655); g.pc = 0x3168; return;
            }
            0x5655 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x566C => {
                g.tick(16); g.push16(0x566F); g.pc = 0x3C29; return;
            }
            0x566F => {
                g.tick(12); g.set_hl(0x5691);
                g.tick(12); g.set_de(0x567F);
                g.tick(12); g.a = g.read8(0xD5F8);
                g.tick(16); g.push16(0x567B); g.pc = 0x30FC; return;
            }
            0x567B => {
                g.tick(12); g.write8(0xD5F8, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56A4 => {
                g.tick(12); g.set_hl(0x5691);
                g.tick(16); g.push16(0x56AA); g.pc = 0x3168; return;
            }
            0x56AA => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x56C6 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_15_56d0(g: &mut Gb) {
    loop {
        match g.pc {
            0x56D0 => {
                g.tick(16); g.push16(0x56D3); g.pc = 0x3C29; return;
            }
            0x56D3 => {
                g.tick(12); g.set_hl(0x56FF);
                g.tick(12); g.set_de(0x56E3);
                g.tick(12); g.a = g.read8(0xD603);
                g.tick(16); g.push16(0x56DF); g.pc = 0x30FC; return;
            }
            0x56DF => {
                g.tick(12); g.write8(0xD603, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x576D => {
                g.tick(12); g.set_hl(0x56FF);
                g.tick(12);
                g.pc = 0x57A0;
                if g.should_yield() { return; }
                continue;
            }
            0x5773 => {
                g.tick(12); g.set_hl(0x570B);
                g.tick(12);
                g.pc = 0x57A0;
                if g.should_yield() { return; }
                continue;
            }
            0x5779 => {
                g.tick(12); g.set_hl(0x5717);
                g.tick(12);
                g.pc = 0x57A0;
                if g.should_yield() { return; }
                continue;
            }
            0x577F => {
                g.tick(12); g.set_hl(0x5723);
                g.tick(12);
                g.pc = 0x57A0;
                if g.should_yield() { return; }
                continue;
            }
            0x5785 => {
                g.tick(12); g.set_hl(0x572F);
                g.tick(12);
                g.pc = 0x57A0;
                if g.should_yield() { return; }
                continue;
            }
            0x578B => {
                g.tick(12); g.set_hl(0x573B);
                g.tick(12);
                g.pc = 0x57A0;
                if g.should_yield() { return; }
                continue;
            }
            0x5791 => {
                g.tick(12); g.set_hl(0x5747);
                g.tick(12);
                g.pc = 0x57A0;
                if g.should_yield() { return; }
                continue;
            }
            0x5797 => {
                g.tick(12); g.set_hl(0x5753);
                g.tick(12);
                g.pc = 0x57A0;
                if g.should_yield() { return; }
                continue;
            }
            0x579D => {
                g.tick(12); g.set_hl(0x575F);
                g.pc = 0x57A0;
                if g.should_yield() { return; }
            }
            0x57A0 => {
                g.tick(16); g.push16(0x57A3); g.pc = 0x3168; return;
            }
            0x57A3 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5832 => {
                g.tick(16); g.push16(0x5835); g.pc = 0x3C29; return;
            }
            0x5835 => {
                g.tick(12); g.set_hl(0x5865);
                g.tick(12); g.set_de(0x5845);
                g.tick(12); g.a = g.read8(0xD619);
                g.tick(16); g.push16(0x5841); g.pc = 0x30FC; return;
            }
            0x5841 => {
                g.tick(12); g.write8(0xD619, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58DF => {
                g.tick(12); g.set_hl(0x5865);
                g.tick(16); g.push16(0x58E5); g.pc = 0x3168; return;
            }
            0x58E5 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x58F8 => {
                g.tick(12); g.set_hl(0x5871);
                g.tick(16); g.push16(0x58FE); g.pc = 0x3168; return;
            }
            0x58FE => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5911 => {
                g.tick(12); g.set_hl(0x587D);
                g.tick(16); g.push16(0x5917); g.pc = 0x3168; return;
            }
            0x5917 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x592A => {
                g.tick(12); g.set_hl(0x5889);
                g.tick(16); g.push16(0x5930); g.pc = 0x3168; return;
            }
            0x5930 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5943 => {
                g.tick(12); g.set_hl(0x5895);
                g.tick(16); g.push16(0x5949); g.pc = 0x3168; return;
            }
            0x5949 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x595C => {
                g.tick(12); g.set_hl(0x58A1);
                g.tick(16); g.push16(0x5962); g.pc = 0x3168; return;
            }
            0x5962 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5975 => {
                g.tick(12); g.set_hl(0x58AD);
                g.tick(16); g.push16(0x597B); g.pc = 0x3168; return;
            }
            0x597B => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x598E => {
                g.tick(12); g.set_hl(0x58B9);
                g.tick(16); g.push16(0x5994); g.pc = 0x3168; return;
            }
            0x5994 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x59A7 => {
                g.tick(12); g.set_hl(0x58C5);
                g.tick(16); g.push16(0x59AD); g.pc = 0x3168; return;
            }
            0x59AD => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x59C0 => {
                g.tick(12); g.set_hl(0x58D1);
                g.tick(16); g.push16(0x59C6); g.pc = 0x3168; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_15_59c6(g: &mut Gb) {
    loop {
        match g.pc {
            0x59C6 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x59E7 => {
                g.tick(16); g.push16(0x59EA); g.pc = 0x3C29; return;
            }
            0x59EA => {
                g.tick(12); g.set_hl(0x5A16);
                g.tick(12); g.set_de(0x59FA);
                g.tick(12); g.a = g.read8(0xD61A);
                g.tick(16); g.push16(0x59F6); g.pc = 0x30FC; return;
            }
            0x59F6 => {
                g.tick(12); g.write8(0xD61A, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A90 => {
                g.tick(12); g.set_hl(0x5A16);
                g.tick(16); g.push16(0x5A96); g.pc = 0x3168; return;
            }
            0x5A96 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5AA9 => {
                g.tick(12); g.set_hl(0x5A22);
                g.tick(16); g.push16(0x5AAF); g.pc = 0x3168; return;
            }
            0x5AAF => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5AC2 => {
                g.tick(12); g.set_hl(0x5A2E);
                g.tick(16); g.push16(0x5AC8); g.pc = 0x3168; return;
            }
            0x5AC8 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5ADB => {
                g.tick(12); g.set_hl(0x5A3A);
                g.tick(16); g.push16(0x5AE1); g.pc = 0x3168; return;
            }
            0x5AE1 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5AF4 => {
                g.tick(12); g.set_hl(0x5A46);
                g.tick(16); g.push16(0x5AFA); g.pc = 0x3168; return;
            }
            0x5AFA => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5B0D => {
                g.tick(12); g.set_hl(0x5A52);
                g.tick(16); g.push16(0x5B13); g.pc = 0x3168; return;
            }
            0x5B13 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5B26 => {
                g.tick(12); g.set_hl(0x5A5E);
                g.tick(16); g.push16(0x5B2C); g.pc = 0x3168; return;
            }
            0x5B2C => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5B3F => {
                g.tick(12); g.set_hl(0x5A6A);
                g.tick(16); g.push16(0x5B45); g.pc = 0x3168; return;
            }
            0x5B45 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5B58 => {
                g.tick(12); g.set_hl(0x5A76);
                g.tick(16); g.push16(0x5B5E); g.pc = 0x3168; return;
            }
            0x5B5E => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5B71 => {
                g.tick(12); g.set_hl(0x5A82);
                g.tick(16); g.push16(0x5B77); g.pc = 0x3168; return;
            }
            0x5B77 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5B8E => {
                g.tick(16); g.push16(0x5B91); g.pc = 0x3C29; return;
            }
            0x5B91 => {
                g.tick(12); g.set_hl(0x5BC7);
                g.tick(12); g.set_de(0x5BA1);
                g.tick(12); g.a = g.read8(0xD61B);
                g.tick(16); g.push16(0x5B9D); g.pc = 0x30FC; return;
            }
            0x5B9D => {
                g.tick(12); g.write8(0xD61B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5C41 => {
                g.tick(12); g.set_hl(0x5BC7);
                g.tick(16); g.push16(0x5C47); g.pc = 0x3168; return;
            }
            0x5C47 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5C5A => {
                g.tick(12); g.set_hl(0x5BD3);
                g.tick(16); g.push16(0x5C60); g.pc = 0x3168; return;
            }
            0x5C60 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5C73 => {
                g.tick(12); g.set_hl(0x5BDF);
                g.tick(16); g.push16(0x5C79); g.pc = 0x3168; return;
            }
            0x5C79 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5C8C => {
                g.tick(12); g.set_hl(0x5BEB);
                g.tick(16); g.push16(0x5C92); g.pc = 0x3168; return;
            }
            0x5C92 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5CA5 => {
                g.tick(12); g.set_hl(0x5BF7);
                g.tick(16); g.push16(0x5CAB); g.pc = 0x3168; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_15_5cab(g: &mut Gb) {
    loop {
        match g.pc {
            0x5CAB => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5CBE => {
                g.tick(12); g.set_hl(0x5C03);
                g.tick(16); g.push16(0x5CC4); g.pc = 0x3168; return;
            }
            0x5CC4 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5CD7 => {
                g.tick(12); g.set_hl(0x5C0F);
                g.tick(16); g.push16(0x5CDD); g.pc = 0x3168; return;
            }
            0x5CDD => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5CF0 => {
                g.tick(12); g.set_hl(0x5C1B);
                g.tick(16); g.push16(0x5CF6); g.pc = 0x3168; return;
            }
            0x5CF6 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5D09 => {
                g.tick(12); g.set_hl(0x5C27);
                g.tick(16); g.push16(0x5D0F); g.pc = 0x3168; return;
            }
            0x5D0F => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5D22 => {
                g.tick(12); g.set_hl(0x5C33);
                g.tick(16); g.push16(0x5D28); g.pc = 0x3168; return;
            }
            0x5D28 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5D58 => {
                g.tick(16); g.push16(0x5D5B); g.pc = 0x3C29; return;
            }
            0x5D5B => {
                g.tick(12); g.set_hl(0x5D87);
                g.tick(12); g.set_de(0x5D6B);
                g.tick(12); g.a = g.read8(0xD61C);
                g.tick(16); g.push16(0x5D67); g.pc = 0x30FC; return;
            }
            0x5D67 => {
                g.tick(12); g.write8(0xD61C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E01 => {
                g.tick(12); g.set_hl(0x5D87);
                g.tick(12);
                g.pc = 0x5E3A;
                if g.should_yield() { return; }
                continue;
            }
            0x5E07 => {
                g.tick(12); g.set_hl(0x5D93);
                g.tick(12);
                g.pc = 0x5E3A;
                if g.should_yield() { return; }
                continue;
            }
            0x5E0D => {
                g.tick(12); g.set_hl(0x5D9F);
                g.tick(12);
                g.pc = 0x5E3A;
                if g.should_yield() { return; }
                continue;
            }
            0x5E13 => {
                g.tick(12); g.set_hl(0x5DAB);
                g.tick(12);
                g.pc = 0x5E3A;
                if g.should_yield() { return; }
                continue;
            }
            0x5E19 => {
                g.tick(12); g.set_hl(0x5DB7);
                g.tick(12);
                g.pc = 0x5E3A;
                if g.should_yield() { return; }
                continue;
            }
            0x5E1F => {
                g.tick(12); g.set_hl(0x5DC3);
                g.tick(12);
                g.pc = 0x5E3A;
                if g.should_yield() { return; }
                continue;
            }
            0x5E25 => {
                g.tick(12); g.set_hl(0x5DCF);
                g.tick(12);
                g.pc = 0x5E3A;
                if g.should_yield() { return; }
                continue;
            }
            0x5E2B => {
                g.tick(12); g.set_hl(0x5DDB);
                g.tick(12);
                g.pc = 0x5E3A;
                if g.should_yield() { return; }
                continue;
            }
            0x5E31 => {
                g.tick(12); g.set_hl(0x5DE7);
                g.tick(12);
                g.pc = 0x5E3A;
                if g.should_yield() { return; }
                continue;
            }
            0x5E37 => {
                g.tick(12); g.set_hl(0x5DF3);
                g.pc = 0x5E3A;
                if g.should_yield() { return; }
            }
            0x5E3A => {
                g.tick(16); g.push16(0x5E3D); g.pc = 0x3168; return;
            }
            0x5E3D => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5EDB => {
                g.tick(16); g.push16(0x5EDE); g.pc = 0x3C29; return;
            }
            0x5EDE => {
                g.tick(12); g.set_hl(0x5F06);
                g.tick(12); g.set_de(0x5EEE);
                g.tick(12); g.a = g.read8(0xD61D);
                g.tick(16); g.push16(0x5EEA); g.pc = 0x30FC; return;
            }
            0x5EEA => {
                g.tick(12); g.write8(0xD61D, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EF3 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.e; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.l; g.alu_and(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(16);
                g.pc = 0x015F;
                return;
            }
            0x5F74 => {
                g.tick(12); g.set_hl(0x5F06);
                g.tick(16); g.push16(0x5F7A); g.pc = 0x3168; return;
            }
            0x5F7A => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5F7E => {
                g.tick(12); g.set_hl(0x5F12);
                g.tick(16); g.push16(0x5F84); g.pc = 0x3168; return;
            }
            0x5F84 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5F88 => {
                g.tick(12); g.set_hl(0x5F1E);
                g.tick(16); g.push16(0x5F8E); g.pc = 0x3168; return;
            }
            0x5F8E => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_15_5f92(g: &mut Gb) {
    loop {
        match g.pc {
            0x5F92 => {
                g.tick(12); g.set_hl(0x5F2A);
                g.tick(16); g.push16(0x5F98); g.pc = 0x3168; return;
            }
            0x5F98 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5F9C => {
                g.tick(12); g.set_hl(0x5F36);
                g.tick(16); g.push16(0x5FA2); g.pc = 0x3168; return;
            }
            0x5FA2 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5FA6 => {
                g.tick(12); g.set_hl(0x5F42);
                g.tick(16); g.push16(0x5FAC); g.pc = 0x3168; return;
            }
            0x5FAC => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5FB0 => {
                g.tick(12); g.set_hl(0x5F4E);
                g.tick(16); g.push16(0x5FB6); g.pc = 0x3168; return;
            }
            0x5FB6 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5FBA => {
                g.tick(12); g.set_hl(0x5F5A);
                g.tick(16); g.push16(0x5FC0); g.pc = 0x3168; return;
            }
            0x5FC0 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5FC4 => {
                g.tick(12); g.set_hl(0x5F66);
                g.tick(16); g.push16(0x5FCA); g.pc = 0x3168; return;
            }
            0x5FCA => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6060 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x6066 => {
                g.tick(12); g.a = g.read8(0xD727);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6098;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x606D;
                if g.should_yield() { return; }
                continue;
            }
            0x606D => {
                g.tick(12); g.set_hl(0x60A1);
                g.tick(16); g.push16(0x6073); g.pc = 0x3C36; return;
            }
            0x6073 => {
                g.tick(16); g.push16(0x6076); g.pc = 0x35EF; return;
            }
            0x6076 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6093;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x607C;
                if g.should_yield() { return; }
                continue;
            }
            0x607C => {
                g.tick(12); g.set_bc(0x4C01);
                g.tick(16); g.push16(0x6082); g.pc = 0x3E3F; return;
            }
            0x6082 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x608E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6084;
                if g.should_yield() { return; }
                continue;
            }
            0x6084 => {
                g.tick(12); g.set_hl(0xD727);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x60A6);
                g.tick(12);
                g.pc = 0x609B;
                if g.should_yield() { return; }
                continue;
            }
            0x608E => {
                g.tick(12); g.set_hl(0x60BA);
                g.tick(12);
                g.pc = 0x609B;
                if g.should_yield() { return; }
                continue;
            }
            0x6093 => {
                g.tick(12); g.set_hl(0x60B0);
                g.tick(12);
                g.pc = 0x609B;
                if g.should_yield() { return; }
                continue;
            }
            0x6098 => {
                g.tick(12); g.set_hl(0x60B5);
                g.pc = 0x609B;
                if g.should_yield() { return; }
            }
            0x609B => {
                g.tick(16); g.push16(0x609E); g.pc = 0x3C36; return;
            }
            0x609E => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x60E5 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x616C => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x6172 => {
                g.tick(12); g.a = g.read8(0xD727);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x61A4;
                    return;
                }
                g.tick(8);
                g.pc = 0x6179;
                if g.should_yield() { return; }
                continue;
            }
            0x6179 => {
                g.tick(12); g.set_hl(0x61AD);
                g.tick(16); g.push16(0x617F); g.pc = 0x3C36; return;
            }
            0x617F => {
                g.tick(16); g.push16(0x6182); g.pc = 0x35EF; return;
            }
            0x6182 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x619F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6188;
                if g.should_yield() { return; }
                continue;
            }
            0x6188 => {
                g.tick(12); g.set_bc(0x4D01);
                g.tick(16); g.push16(0x618E); g.pc = 0x3E3F; return;
            }
            0x618E => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x619A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6190;
                if g.should_yield() { return; }
                continue;
            }
            0x6190 => {
                g.tick(12); g.set_hl(0xD727);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x10; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x61B2);
                g.tick(12);
                g.pc = 0x61A7;
                return;
            }
            0x619A => {
                g.tick(12); g.set_hl(0x620C);
                g.tick(12);
                g.pc = 0x61A7;
                return;
            }
            0x619F => {
                g.tick(12); g.set_hl(0x6202);
                g.tick(12);
                g.pc = 0x61A7;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_15_61a4(g: &mut Gb) {
    loop {
        match g.pc {
            0x61A4 => {
                g.tick(12); g.set_hl(0x6207);
                g.pc = 0x61A7;
                if g.should_yield() { return; }
            }
            0x61A7 => {
                g.tick(16); g.push16(0x61AA); g.pc = 0x3C36; return;
            }
            0x61AA => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x623F => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x6245 => {
                g.tick(16); g.push16(0x6248); g.pc = 0x36EC; return;
            }
            0x6248 => {
                g.tick(12); g.a = g.read8(0xDA47);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x62E9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x624F;
                if g.should_yield() { return; }
                continue;
            }
            0x624F => {
                g.tick(12); g.set_hl(0x6441);
                g.tick(16); g.push16(0x6255); g.pc = 0x3C36; return;
            }
            0x6255 => {
                g.tick(16); g.push16(0x6258); g.pc = 0x35EF; return;
            }
            0x6258 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0x646D);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x643B;
                    return;
                }
                g.tick(12);
                g.pc = 0x6262;
                if g.should_yield() { return; }
                continue;
            }
            0x6262 => {
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0x6477);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x643B;
                    return;
                }
                g.tick(12);
                g.pc = 0x626C;
                if g.should_yield() { return; }
                continue;
            }
            0x626C => {
                g.tick(12); g.set_hl(0x6446);
                g.tick(16); g.push16(0x6272); g.pc = 0x3C36; return;
            }
            0x6272 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(16); g.push16(0x627F); g.pc = 0x11C8; return;
            }
            0x627F => {
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x6283); g.pc = 0x3DD8; return;
            }
            0x6283 => {
                g.tick(16); g.push16(0x6286); g.pc = 0x3DC2; return;
            }
            0x6286 => {
                g.tick(16); g.push16(0x6289); g.pc = 0x1E6F; return;
            }
            0x6289 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.set_hl(0x6469);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x643B;
                    return;
                }
                g.tick(12);
                g.pc = 0x6290;
                if g.should_yield() { return; }
                continue;
            }
            0x6290 => {
                g.tick(12); g.set_hl(0x5759);
                g.tick(8); g.b = 0x08;
                g.tick(16); g.push16(0x6298); g.pc = 0x3E84; return;
            }
            0x6298 => {
                g.tick(12); g.set_hl(0x647C);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x643B;
                    return;
                }
                g.tick(12);
                g.pc = 0x629E;
                if g.should_yield() { return; }
                continue;
            }
            0x629E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC2B, g.a);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(16); g.push16(0x62AB); g.pc = 0x139A; return;
            }
            0x62AB => {
                g.tick(12); g.set_hl(0x644B);
                g.tick(16); g.push16(0x62B1); g.pc = 0x3C36; return;
            }
            0x62B1 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xDA47, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCF94, g.a);
                g.tick(16); g.push16(0x62BE); g.pc = 0x3A59; return;
            }
            0x62BE => {
                g.tick(12); g.set_hl(0x4E18);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x62C6); g.pc = 0x3E84; return;
            }
            0x62C6 => {
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF94, g.a);
                g.tick(16); g.push16(0x62CE); g.pc = 0x3914; return;
            }
            0x62CE => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x62D9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x62D1;
                if g.should_yield() { return; }
                continue;
            }
            0x62D1 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(16); g.push16(0x62D7); g.pc = 0x118B; return;
            }
            0x62D7 => {
                g.tick(12);
                g.pc = 0x62E3;
                if g.should_yield() { return; }
                continue;
            }
            0x62D9 => {
                g.tick(8); g.e = 0x1B;
                g.tick(12); g.set_hl(0x4000);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x62E3); g.pc = 0x3E84; return;
            }
            0x62E3 => {
                g.tick(12); g.set_hl(0x6450);
                g.tick(16);
                g.pc = 0x643B;
                return;
            }
            0x62E9 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xDA48);
                g.tick(16); g.push16(0x62F0); g.pc = 0x139A; return;
            }
            0x62F0 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(16); g.push16(0x62F8); g.pc = 0x1132; return;
            }
            0x62F8 => {
                g.tick(12); g.set_hl(0x4D99);
                g.tick(8); g.b = 0x16;
                g.tick(16); g.push16(0x6300); g.pc = 0x3E84; return;
            }
            0x6300 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_cp(0x64);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x631D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6305;
                if g.should_yield() { return; }
                continue;
            }
            0x6305 => {
                g.tick(8); g.d = 0x64;
                g.tick(12); g.set_hl(0x4DC0);
                g.tick(8); g.b = 0x16;
                g.tick(16); g.push16(0x630F); g.pc = 0x3E84; return;
            }
            0x630F => {
                g.tick(12); g.set_hl(0xDA6C);
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.d = 0x64;
                g.pc = 0x631D;
                if g.should_yield() { return; }
            }
            0x631D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD3E, g.a);
                g.tick(12); g.set_hl(0xDA61);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x6464);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x633B;
                    return;
                }
                g.tick(8);
                g.pc = 0x632F;
                if g.should_yield() { return; }
                continue;
            }
            0x632F => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(12); g.write8(0xCD3E, g.a);
                g.tick(12); g.set_hl(0x6455);
                g.pc = 0x633B;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

