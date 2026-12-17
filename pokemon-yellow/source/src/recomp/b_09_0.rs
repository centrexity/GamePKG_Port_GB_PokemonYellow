// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x09 (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_09_41cf(g: &mut Gb) {
    loop {
        match g.pc {
            0x41CF => {
                g.tick(4); g.op_rrca();
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_t = g.l; g.alu_or(v_t);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_and(v_t);
                g.tick(4); let v_t = g.e; g.d = v_t;
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x6085;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x41DC;
                if g.should_yield() { return; }
                continue;
            }
            0x41DC => {
                g.tick(8); g.push16(0x41DD); g.pc = 0x0018; return;
            }
            0x41DD => {
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.b; g.alu_xor(v_t);
                if !g.flag_c() {
                    g.tick(16); g.push16(0x41E2); g.pc = 0x3530; return;
                }
                g.tick(12);
                g.pc = 0x41E2;
                if g.should_yield() { return; }
                continue;
            }
            0x41E2 => {
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(8); g.push16(0x41E7); g.pc = 0x0008; return;
            }
            0x41E7 => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.h; g.alu_cp(v_t);
                g.tick(12);
                g.pc = 0x423F;
                if g.should_yield() { return; }
                continue;
            }
            0x423F => {
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(8); g.h = 0x95;
                g.tick(8); g.sp = g.sp.wrapping_add(1);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_and(v_t);
                g.tick(4); let v_t = g.a; g.alu_or(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(8); g.d = 0x32;
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(16); g.sp = g.alu_add_sp(0x50);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(12);
                g.pc = 0x4268;
                if g.should_yield() { return; }
                continue;
            }
            0x4268 => {
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4); let v_t = g.c; g.alu_xor(v_t);
                g.tick(8); g.alu_add_hl(g.sp);
                g.tick(4); let v_t = g.d; g.l = v_t;
                g.tick(4); let v_t = g.e; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x4270); g.pc = 0xEDDC; return;
                }
                g.tick(12);
                g.pc = 0x4270;
                if g.should_yield() { return; }
                continue;
            }
            0x4270 => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                g.tick(4); if !g.ime { g.ime_delay = 1; }
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.pc = 0x4276; if g.should_yield() { return; }
                g.tick(8); g.push16(0x4277); g.pc = 0x0000; return;
            }
            0x4277 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); g.do_stop(); g.pc = 0x427A; return;
            }
            0x427A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6085 => {
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xF9CA);
                g.tick(4); g.op_rrca();
                g.tick(16); g.sp = g.alu_add_sp(0xFF);
                g.tick(8); g.h = 0x34;
                g.tick(4); g.op_rra();
                g.tick(8); g.push16(0x6094); g.pc = 0x0038; return;
            }
            0x6094 => {
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.push16(0x6096); g.pc = 0x0038; return;
            }
            0x6096 => {
                g.tick(4); if !g.ime { g.ime_delay = 1; }
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.pc = 0x6098; if g.should_yield() { return; }
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.alu_cp(0xFF);
                g.pc = 0x609C;
                return;
            }
            0x7D20 => {
                g.tick(16); g.push16(0x7D23); g.pc = 0x3ED7; return;
            }
            0x7D23 => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x7D27); g.pc = 0x132F; return;
            }
            0x7D27 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xD0BD);
                g.tick(16); g.push16(0x7D2F); g.pc = 0x7D3E; return;
            }
            0x7D2F => {
                g.tick(12); g.a = g.read8(0xD0BD);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD0BE);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7D41;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7D3A;
                if g.should_yield() { return; }
                continue;
            }
            0x7D3A => {
                g.tick(12); g.set_bc(0x0028);
                g.tick(8); g.alu_add_hl(g.bc());
                g.pc = 0x7D3E;
                if g.should_yield() { return; }
            }
            0x7D3E => {
                g.tick(8); g.push16(g.hl());
                g.tick(12);
                g.pc = 0x7D54;
                if g.should_yield() { return; }
                continue;
            }
            0x7D41 => {
                g.tick(8); g.a = 0x7F;
                g.tick(12); g.set_bc(0x0013);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_bc(0x0006);
                g.tick(16);
                g.pc = 0x166E;
                return;
            }
            0x7D4D => {
                g.tick(16); g.push16(0x7D50); g.pc = 0x3ED7; return;
            }
            0x7D50 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCFD4);
                g.pc = 0x7D54;
                if g.should_yield() { return; }
            }
            0x7D54 => {
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(12); g.set_hl(0x7D63);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16);
                g.pc = 0x1723;
                return;
            }
            0x7DFF => {
                g.tick(12); g.set_hl(0x7E19);
                g.tick(12); g.a = g.read8(0xD030);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.set_de(0xCD6D);
                g.pc = 0x7E11;
                if g.should_yield() { return; }
            }
            0x7E11 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.alu_cp(0x50);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7E11;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E18;
                if g.should_yield() { return; }
                continue;
            }
            0x7E18 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

