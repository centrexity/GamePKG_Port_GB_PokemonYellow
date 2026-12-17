// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x20 (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_20_6bd4(g: &mut Gb) {
    loop {
        match g.pc {
            0x6BD4 => {
                g.tick(12); g.write8(0xC001, g.a);
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6C55;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6BDF;
                if g.should_yield() { return; }
                continue;
            }
            0x6BDF => {
                g.tick(8); g.alu_cp(0x98);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6BF4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6BE4;
                if g.should_yield() { return; }
                continue;
            }
            0x6BE4 => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x6BF4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6BE7;
                if g.should_yield() { return; }
                continue;
            }
            0x6BE7 => {
                g.tick(8); g.alu_cp(0xA3);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6BEE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6BEB;
                if g.should_yield() { return; }
                continue;
            }
            0x6BEB => {
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x6BF4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6BEE;
                if g.should_yield() { return; }
                continue;
            }
            0x6BEE => {
                g.tick(16); g.push16(0x6BF1); g.pc = 0x22AA; return;
            }
            0x6BF1 => {
                g.tick(16);
                g.pc = 0x6C59;
                if g.should_yield() { return; }
                continue;
            }
            0x6BF4 => {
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
                g.pc = 0x6C0D;
                if g.should_yield() { return; }
            }
            0x6C0D => {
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
                    g.pc = 0x6C49;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6C2C;
                if g.should_yield() { return; }
                continue;
            }
            0x6C2C => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.alu_cp(0x07);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6C40;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6C31;
                if g.should_yield() { return; }
                continue;
            }
            0x6C31 => {
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(8); g.alu_cp(0x14);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6C39;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6C38;
                if g.should_yield() { return; }
                continue;
            }
            0x6C38 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6C39 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x14);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6C49;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6C3E;
                if g.should_yield() { return; }
                continue;
            }
            0x6C3E => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6C49;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6C40;
                if g.should_yield() { return; }
                continue;
            }
            0x6C40 => {
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6C49;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6C46;
                if g.should_yield() { return; }
                continue;
            }
            0x6C46 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6C49;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6C48;
                if g.should_yield() { return; }
                continue;
            }
            0x6C48 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6C49 => {
                g.tick(16); g.push16(0x6C4C); g.pc = 0x22C0; return;
            }
            0x6C4C => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6C59;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6C51;
                if g.should_yield() { return; }
                continue;
            }
            0x6C51 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(16);
                g.pc = 0x6C0D;
                if g.should_yield() { return; }
                continue;
            }
            0x6C55 => {
                g.tick(16); g.push16(0x6C58); g.pc = 0x22D6; return;
            }
            0x6C58 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6C59 => {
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
                g.pc = 0x6C7B;
                if g.should_yield() { return; }
            }
            0x6C7B => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6C83;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6C7E;
                if g.should_yield() { return; }
                continue;
            }
            0x6C7E => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x6C7B;
                if g.should_yield() { return; }
                continue;
            }
            0x6C83 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_cp(0x03);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6C93;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6C8D;
                if g.should_yield() { return; }
                continue;
            }
            0x6C8D => {
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.pc = 0x6C93;
                if g.should_yield() { return; }
            }
            0x6C93 => {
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
                    g.pc = 0x6C7B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6CB3;
                if g.should_yield() { return; }
                continue;
            }
            0x6CB3 => {
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(8); g.alu_cp(0x14);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6CBC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6CBA;
                if g.should_yield() { return; }
                continue;
            }
            0x6CBA => {
                g.tick(12);
                g.pc = 0x6CE6;
                if g.should_yield() { return; }
                continue;
            }
            0x6CBC => {
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(8); g.alu_cp(0x86);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6CE6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6CC3;
                if g.should_yield() { return; }
                continue;
            }
            0x6CC3 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6CC7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6CC5;
                if g.should_yield() { return; }
                continue;
            }
            0x6CC5 => {
                g.tick(12);
                g.pc = 0x6CE6;
                if g.should_yield() { return; }
                continue;
            }
            0x6CC7 => {
                g.tick(12); g.set_hl(0xC02A);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC012);
                g.tick(12); g.set_de(0x6CE7);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xC005);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6CE6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6CDD;
                if g.should_yield() { return; }
                continue;
            }
            0x6CDD => {
                g.tick(8); g.a = g.read8(0xFF24);
                g.tick(12); g.write8(0xC005, g.a);
                g.tick(8); g.a = 0x77;
                g.tick(8); g.write8(0xFF24, g.a);
                g.pc = 0x6CE6;
                if g.should_yield() { return; }
            }
            0x6CE6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

