// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x0F (part 4).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_0f_5f00(g: &mut Gb) {
    loop {
        match g.pc {
            0x5F00 => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EF8;
                    return;
                }
                g.tick(8);
                g.pc = 0x5F03;
                if g.should_yield() { return; }
                continue;
            }
            0x5F03 => {
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.set_hl(0xD02C);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EF8;
                    return;
                }
                g.tick(8);
                g.pc = 0x5F11;
                if g.should_yield() { return; }
                continue;
            }
            0x5F11 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xD01B);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCCDC, g.a);
                g.tick(16); g.push16(0x5F22); g.pc = 0x6C44; return;
            }
            0x5F22 => {
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F26 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F41 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xD0D6);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCFD3);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5F4E;
                if g.should_yield() { return; }
                continue;
            }
            0x5F4E => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x14);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5F88;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F53;
                if g.should_yield() { return; }
                continue;
            }
            0x5F53 => {
                g.tick(12); g.set_hl(0xCFF7);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(12); g.a = g.read8(0xD068);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5F64;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F60;
                if g.should_yield() { return; }
                continue;
            }
            0x5F60 => {
                g.tick(8);
                let v_r = g.cb_sla(g.c); g.c = v_r;
                g.tick(8);
                let v_r = g.cb_rl(g.b); g.b = v_r;
                g.pc = 0x5F64;
                if g.should_yield() { return; }
            }
            0x5F64 => {
                g.tick(12); g.set_hl(0xD024);
                g.tick(12); g.a = g.read8(0xD05D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FBB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F6D;
                if g.should_yield() { return; }
                continue;
            }
            0x5F6D => {
                g.tick(8); g.c = 0x03;
                g.tick(16); g.push16(0x5F72); g.pc = 0x608E; return;
            }
            0x5F72 => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xD18E);
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x5F85); g.pc = 0x3A74; return;
            }
            0x5F85 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12);
                g.pc = 0x5FBB;
                if g.should_yield() { return; }
                continue;
            }
            0x5F88 => {
                g.tick(12); g.set_hl(0xCFFB);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(12); g.a = g.read8(0xD068);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5F99;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F95;
                if g.should_yield() { return; }
                continue;
            }
            0x5F95 => {
                g.tick(8);
                let v_r = g.cb_sla(g.c); g.c = v_r;
                g.tick(8);
                let v_r = g.cb_rl(g.b); g.b = v_r;
                g.pc = 0x5F99;
                if g.should_yield() { return; }
            }
            0x5F99 => {
                g.tick(12); g.set_hl(0xD02A);
                g.tick(12); g.a = g.read8(0xD05D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FBB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FA2;
                if g.should_yield() { return; }
                continue;
            }
            0x5FA2 => {
                g.tick(8); g.c = 0x05;
                g.tick(16); g.push16(0x5FA7); g.pc = 0x608E; return;
            }
            0x5FA7 => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xD194);
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x5FBA); g.pc = 0x3A74; return;
            }
            0x5FBA => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.pc = 0x5FBB;
                if g.should_yield() { return; }
            }
            0x5FBB => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FD6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FC1;
                if g.should_yield() { return; }
                continue;
            }
            0x5FC1 => {
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.c); g.c = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.c); g.c = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.h); g.h = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.l); g.l = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.h); g.h = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.l); g.l = v_r;
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(4); let v_t = g.h; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FD6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FD5;
                if g.should_yield() { return; }
                continue;
            }
            0x5FD5 => {
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.pc = 0x5FD6;
                if g.should_yield() { return; }
            }
            0x5FD6 => {
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD021);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xD05D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FE3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FE1;
                if g.should_yield() { return; }
                continue;
            }
            0x5FE1 => {
                g.tick(8);
                let v_r = g.cb_sla(g.e); g.e = v_r;
                g.pc = 0x5FE3;
                if g.should_yield() { return; }
            }
            0x5FE3 => {
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5FE7 => {
                g.tick(12); g.set_hl(0xD0D6);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCFCD);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5FF4;
                if g.should_yield() { return; }
                continue;
            }
            0x5FF4 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x14);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x602E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FF9;
                if g.should_yield() { return; }
                continue;
            }
            0x5FF9 => {
                g.tick(12); g.set_hl(0xD026);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(12); g.a = g.read8(0xD063);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x600A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6006;
                if g.should_yield() { return; }
                continue;
            }
            0x6006 => {
                g.tick(8);
                let v_r = g.cb_sla(g.c); g.c = v_r;
                g.tick(8);
                let v_r = g.cb_rl(g.b); g.b = v_r;
                g.pc = 0x600A;
                if g.should_yield() { return; }
            }
            0x600A => {
                g.tick(12); g.set_hl(0xCFF5);
                g.tick(12); g.a = g.read8(0xD05D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6061;
                    return;
                }
                g.tick(8);
                g.pc = 0x6013;
                if g.should_yield() { return; }
                continue;
            }
            0x6013 => {
                g.tick(12); g.set_hl(0xD190);
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x601F); g.pc = 0x3A74; return;
            }
            0x601F => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x6028); g.pc = 0x608E; return;
            }
            0x6028 => {
                g.tick(12); g.set_hl(0xFF97);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12);
                g.pc = 0x6061;
                return;
            }
            0x602E => {
                g.tick(12); g.set_hl(0xD02A);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(12); g.a = g.read8(0xD063);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x603F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x603B;
                if g.should_yield() { return; }
                continue;
            }
            0x603B => {
                g.tick(8);
                let v_r = g.cb_sla(g.c); g.c = v_r;
                g.tick(8);
                let v_r = g.cb_rl(g.b); g.b = v_r;
                g.pc = 0x603F;
                if g.should_yield() { return; }
            }
            0x603F => {
                g.tick(12); g.set_hl(0xCFFB);
                g.tick(12); g.a = g.read8(0xD05D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6061;
                    return;
                }
                g.tick(8);
                g.pc = 0x6048;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_6048(g: &mut Gb) {
    loop {
        match g.pc {
            0x6048 => {
                g.tick(12); g.set_hl(0xD194);
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x6054); g.pc = 0x3A74; return;
            }
            0x6054 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.c = 0x05;
                g.tick(16); g.push16(0x605D); g.pc = 0x608E; return;
            }
            0x605D => {
                g.tick(12); g.set_hl(0xFF97);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.pc = 0x6061;
                if g.should_yield() { return; }
            }
            0x6061 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x607C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6067;
                if g.should_yield() { return; }
                continue;
            }
            0x6067 => {
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.c); g.c = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.c); g.c = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.h); g.h = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.l); g.l = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.h); g.h = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.l); g.l = v_r;
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(4); let v_t = g.h; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x607C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x607B;
                if g.should_yield() { return; }
                continue;
            }
            0x607B => {
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.pc = 0x607C;
                if g.should_yield() { return; }
            }
            0x607C => {
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCFF2);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xD05D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6089;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6087;
                if g.should_yield() { return; }
                continue;
            }
            0x6087 => {
                g.tick(8);
                let v_r = g.cb_sla(g.e); g.e = v_r;
                g.pc = 0x6089;
                if g.should_yield() { return; }
            }
            0x6089 => {
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x608E => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60B2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6097;
                if g.should_yield() { return; }
                continue;
            }
            0x6097 => {
                g.tick(12); g.set_hl(0xD8C5);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(8);
                let v_r = g.cb_sla(g.c); g.c = v_r;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xCFE7);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x60A9); g.pc = 0x3A74; return;
            }
            0x60A9 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x60B2 => {
                g.tick(12); g.a = g.read8(0xCFF2);
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(12); g.a = g.read8(0xCFE4);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(16); g.push16(0x60C1); g.pc = 0x132F; return;
            }
            0x60C1 => {
                g.tick(12); g.set_hl(0xCFF0);
                g.tick(12); g.set_de(0xCFAE);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xCFA3);
                g.tick(16); g.push16(0x60D5); g.pc = 0x393F; return;
            }
            0x60D5 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x60D7 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.a = g.read8(0xCFD2);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60E2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60DF;
                if g.should_yield() { return; }
                continue;
            }
            0x60DF => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.pc = 0x60E2;
                if g.should_yield() { return; }
            }
            0x60E2 => {
                g.tick(8); g.alu_cp(0x07);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60EB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60E6;
                if g.should_yield() { return; }
                continue;
            }
            0x60E6 => {
                g.tick(8);
                let v_r = g.cb_srl(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60EB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60EA;
                if g.should_yield() { return; }
                continue;
            }
            0x60EA => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.pc = 0x60EB;
                if g.should_yield() { return; }
            }
            0x60EB => {
                g.tick(8); g.alu_cp(0x1D);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60FB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60EF;
                if g.should_yield() { return; }
                continue;
            }
            0x60EF => {
                g.tick(8); g.alu_cp(0x1E);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60FB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60F3;
                if g.should_yield() { return; }
                continue;
            }
            0x60F3 => {
                g.tick(8); g.alu_cp(0x26);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6188;
                    return;
                }
                g.tick(12);
                g.pc = 0x60F8;
                if g.should_yield() { return; }
                continue;
            }
            0x60F8 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x60FB;
                if g.should_yield() { return; }
                continue;
            }
            0x60FB => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xFF95);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x610B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6106;
                if g.should_yield() { return; }
                continue;
            }
            0x6106 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x610B;
                if g.should_yield() { return; }
            }
            0x610B => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x05;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x6116); g.pc = 0x38B2; return;
            }
            0x6116 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x611E); g.pc = 0x38A5; return;
            }
            0x611E => {
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x6122); g.pc = 0x38A5; return;
            }
            0x6122 => {
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x6128); g.pc = 0x38B2; return;
            }
            0x6128 => {
                g.tick(8); g.write8(g.hl(), 0x32);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x612F); g.pc = 0x38B2; return;
            }
            0x612F => {
                g.tick(12); g.set_hl(0xD0D6);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.write8(0xFF98, g.a);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6142;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x613A;
                if g.should_yield() { return; }
                continue;
            }
            0x613A => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6176;
                    return;
                }
                g.tick(8);
                g.pc = 0x6142;
                if g.should_yield() { return; }
                continue;
            }
            0x6142 => {
                g.tick(8); g.a = g.read8(0xFF95);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(4); let v_t = g.a; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6176;
                    return;
                }
                g.tick(8);
                g.pc = 0x614A;
                if g.should_yield() { return; }
                continue;
            }
            0x614A => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x615A;
                    return;
                }
                g.tick(8);
                g.pc = 0x6150;
                if g.should_yield() { return; }
                continue;
            }
            0x6150 => {
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6176;
                    return;
                }
                g.tick(8);
                g.pc = 0x6154;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_6154(g: &mut Gb) {
    loop {
        match g.pc {
            0x6154 => {
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(8); g.alu_cp(0xE6);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6176;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x615A;
                if g.should_yield() { return; }
                continue;
            }
            0x615A => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6176;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6167;
                if g.should_yield() { return; }
                continue;
            }
            0x6167 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x03);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x617C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x616C;
                if g.should_yield() { return; }
                continue;
            }
            0x616C => {
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6176;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6170;
                if g.should_yield() { return; }
                continue;
            }
            0x6170 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.alu_cp(0xE6);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x617C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6176;
                if g.should_yield() { return; }
                continue;
            }
            0x6176 => {
                g.tick(8); g.a = 0x03;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0xE5;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.pc = 0x617C;
                if g.should_yield() { return; }
            }
            0x617C => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_add(0x02);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6184;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6183;
                if g.should_yield() { return; }
                continue;
            }
            0x6183 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.pc = 0x6184;
                if g.should_yield() { return; }
            }
            0x6184 => {
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6188 => {
                g.tick(16); g.push16(0x618B); g.pc = 0x70A7; return;
            }
            0x618B => {
                g.tick(12); g.a = g.read8(0xD05E);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6195 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD05D, g.a);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.a = g.read8(0xCFE4);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x61A4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x61A1;
                if g.should_yield() { return; }
                continue;
            }
            0x61A1 => {
                g.tick(12); g.a = g.read8(0xD013);
                g.pc = 0x61A4;
                if g.should_yield() { return; }
            }
            0x61A4 => {
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(16); g.push16(0x61AA); g.pc = 0x132F; return;
            }
            0x61AA => {
                g.tick(12); g.a = g.read8(0xD0BB);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0xCFD3);
                g.tick(12); g.set_de(0xD062);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x61C1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x61BB;
                if g.should_yield() { return; }
                continue;
            }
            0x61BB => {
                g.tick(12); g.set_hl(0xCFCD);
                g.tick(12); g.set_de(0xD067);
                g.pc = 0x61C1;
                if g.should_yield() { return; }
            }
            0x61C1 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x61C4;
                if g.should_yield() { return; }
                continue;
            }
            0x61C4 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x61D3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x61CB;
                if g.should_yield() { return; }
                continue;
            }
            0x61CB => {
                g.tick(8);
                let v_r = g.cb_sla(g.b); g.b = v_r;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x61D5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x61CF;
                if g.should_yield() { return; }
                continue;
            }
            0x61CF => {
                g.tick(8); g.b = 0xFF;
                g.tick(12);
                g.pc = 0x61D5;
                if g.should_yield() { return; }
                continue;
            }
            0x61D3 => {
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.pc = 0x61D5;
                if g.should_yield() { return; }
            }
            0x61D5 => {
                g.tick(12); g.set_hl(0x6200);
                g.pc = 0x61D8;
                if g.should_yield() { return; }
            }
            0x61D8 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x61E3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x61DC;
                if g.should_yield() { return; }
                continue;
            }
            0x61DC => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x61D8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x61DF;
                if g.should_yield() { return; }
                continue;
            }
            0x61DF => {
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x61EF;
                if g.should_yield() { return; }
                continue;
            }
            0x61E3 => {
                g.tick(8);
                let v_r = g.cb_sla(g.b); g.b = v_r;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x61E9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x61E7;
                if g.should_yield() { return; }
                continue;
            }
            0x61E7 => {
                g.tick(8); g.b = 0xFF;
                g.pc = 0x61E9;
                if g.should_yield() { return; }
            }
            0x61E9 => {
                g.tick(8);
                let v_r = g.cb_sla(g.b); g.b = v_r;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x61EF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x61ED;
                if g.should_yield() { return; }
                continue;
            }
            0x61ED => {
                g.tick(8); g.b = 0xFF;
                g.pc = 0x61EF;
                if g.should_yield() { return; }
            }
            0x61EF => {
                g.tick(16); g.push16(0x61F2); g.pc = 0x7027; return;
            }
            0x61F2 => {
                g.tick(8);
                let v_r = g.cb_rlc(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_rlc(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_rlc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x61FA;
                if g.should_yield() { return; }
                continue;
            }
            0x61FA => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD05D, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6205 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0xCCDD);
                g.tick(12); g.set_de(0xCFCD);
                g.tick(12); g.a = g.read8(0xCCDC);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x621C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6213;
                if g.should_yield() { return; }
                continue;
            }
            0x6213 => {
                g.tick(12); g.set_hl(0xCCDC);
                g.tick(12); g.set_de(0xCFD3);
                g.tick(12); g.a = g.read8(0xCCDD);
                g.pc = 0x621C;
                if g.should_yield() { return; }
            }
            0x621C => {
                g.tick(8); g.alu_cp(0x44);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x621F;
                if g.should_yield() { return; }
                continue;
            }
            0x621F => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD05E, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x44);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6228;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_6228(g: &mut Gb) {
    loop {
        match g.pc {
            0x6228 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x622B;
                if g.should_yield() { return; }
                continue;
            }
            0x622B => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6236;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6230;
                if g.should_yield() { return; }
                continue;
            }
            0x6230 => {
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6236;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6234;
                if g.should_yield() { return; }
                continue;
            }
            0x6234 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6236 => {
                g.tick(12); g.set_hl(0xD0D6);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x623C;
                if g.should_yield() { return; }
                continue;
            }
            0x623C => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6248;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6244;
                if g.should_yield() { return; }
                continue;
            }
            0x6244 => {
                g.tick(8); g.a = 0xFF;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x6248;
                if g.should_yield() { return; }
            }
            0x6248 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD05E, g.a);
                g.tick(16); g.push16(0x624F); g.pc = 0x66F1; return;
            }
            0x624F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6251 => {
                g.tick(12); g.a = g.read8(0xCFD2);
                g.tick(8); g.alu_cp(0x26);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x62B4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6258;
                if g.should_yield() { return; }
                continue;
            }
            0x6258 => {
                g.tick(8); g.alu_cp(0x28);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6269;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x625C;
                if g.should_yield() { return; }
                continue;
            }
            0x625C => {
                g.tick(8); g.alu_cp(0x29);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6281;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6260;
                if g.should_yield() { return; }
                continue;
            }
            0x6260 => {
                g.tick(12); g.a = g.read8(0xCFD3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x630F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6267;
                if g.should_yield() { return; }
                continue;
            }
            0x6267 => {
                g.tick(12);
                g.pc = 0x62B4;
                if g.should_yield() { return; }
                continue;
            }
            0x6269 => {
                g.tick(12); g.set_hl(0xCFE5);
                g.tick(12); g.set_de(0xD0D6);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_rr(g.a); g.a = v_r;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x62B4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x627C;
                if g.should_yield() { return; }
                continue;
            }
            0x627C => {
                g.tick(8); g.a = 0x01;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12);
                g.pc = 0x62B4;
                if g.should_yield() { return; }
                continue;
            }
            0x6281 => {
                g.tick(12); g.set_hl(0xD021);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCFD1);
                g.tick(8); g.alu_cp(0x45);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x62AD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x628D;
                if g.should_yield() { return; }
                continue;
            }
            0x628D => {
                g.tick(8); g.alu_cp(0x65);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x62AD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6291;
                if g.should_yield() { return; }
                continue;
            }
            0x6291 => {
                g.tick(8); g.b = 0x14;
                g.tick(8); g.alu_cp(0x31);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x62AD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6297;
                if g.should_yield() { return; }
                continue;
            }
            0x6297 => {
                g.tick(8); g.b = 0x28;
                g.tick(8); g.alu_cp(0x52);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x62AD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x629D;
                if g.should_yield() { return; }
                continue;
            }
            0x629D => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x62A3;
                if g.should_yield() { return; }
            }
            0x62A3 => {
                g.tick(16); g.push16(0x62A6); g.pc = 0x7027; return;
            }
            0x62A6 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x62A3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x62A9;
                if g.should_yield() { return; }
                continue;
            }
            0x62A9 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x62A3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x62AC;
                if g.should_yield() { return; }
                continue;
            }
            0x62AC => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x62AD;
                if g.should_yield() { return; }
            }
            0x62AD => {
                g.tick(12); g.set_hl(0xD0D6);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x62B4;
                if g.should_yield() { return; }
            }
            0x62B4 => {
                g.tick(12); g.set_hl(0xD0D6);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x630F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x62BD;
                if g.should_yield() { return; }
                continue;
            }
            0x62BD => {
                g.tick(12); g.a = g.read8(0xD067);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x63D0;
                    return;
                }
                g.tick(12);
                g.pc = 0x62C5;
                if g.should_yield() { return; }
                continue;
            }
            0x62C5 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCFE6);
                g.tick(12); g.write8(0xCEEB, g.a);
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(12); g.write8(0xCFE6, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCFE5);
                g.tick(12); g.write8(0xCEEC, g.a);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(12); g.write8(0xCFE5, g.a);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x62ED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x62DF;
                if g.should_yield() { return; }
                continue;
            }
            0x62DF => {
                g.tick(12); g.a = g.read8(0xCEEC);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCEEB);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xCFE5);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x62ED;
                if g.should_yield() { return; }
            }
            0x62ED => {
                g.tick(12); g.set_hl(0xCFF3);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCEEA, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEE9, g.a);
                g.tick(12); g.set_hl(0xCFE5);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCEEE, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEED, g.a);
                g.tick(12); g.set_hl(0xC3CA);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF93, g.a);
                g.tick(8); g.a = 0x48;
                g.tick(16); g.push16(0x630F); g.pc = 0x3EB4; return;
            }
            0x630F => {
                g.tick(16);
                g.pc = 0x4E1F;
                return;
            }
            0x6312 => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.tick(8); g.alu_cp(0x26);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6372;
                    return;
                }
                g.tick(8);
                g.pc = 0x6319;
                if g.should_yield() { return; }
                continue;
            }
            0x6319 => {
                g.tick(8); g.alu_cp(0x28);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x632A;
                    return;
                }
                g.tick(8);
                g.pc = 0x631D;
                if g.should_yield() { return; }
                continue;
            }
            0x631D => {
                g.tick(8); g.alu_cp(0x29);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6342;
                    return;
                }
                g.tick(8);
                g.pc = 0x6321;
                if g.should_yield() { return; }
                continue;
            }
            0x6321 => {
                g.tick(12); g.a = g.read8(0xCFCD);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x63CD;
                    return;
                }
                g.tick(12);
                g.pc = 0x6328;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_6328(g: &mut Gb) {
    loop {
        match g.pc {
            0x6328 => {
                g.tick(12);
                g.pc = 0x6372;
                if g.should_yield() { return; }
                continue;
            }
            0x632A => {
                g.tick(12); g.set_hl(0xD014);
                g.tick(12); g.set_de(0xD0D6);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_rr(g.a); g.a = v_r;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6372;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x633D;
                if g.should_yield() { return; }
                continue;
            }
            0x633D => {
                g.tick(8); g.a = 0x01;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12);
                g.pc = 0x6372;
                if g.should_yield() { return; }
                continue;
            }
            0x6342 => {
                g.tick(12); g.set_hl(0xCFF2);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCFCB);
                g.tick(8); g.alu_cp(0x45);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x636B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x634E;
                if g.should_yield() { return; }
                continue;
            }
            0x634E => {
                g.tick(8); g.alu_cp(0x65);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x636B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6352;
                if g.should_yield() { return; }
                continue;
            }
            0x6352 => {
                g.tick(8); g.b = 0x14;
                g.tick(8); g.alu_cp(0x31);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x636B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6358;
                if g.should_yield() { return; }
                continue;
            }
            0x6358 => {
                g.tick(8); g.b = 0x28;
                g.tick(8); g.alu_cp(0x52);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x636B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x635E;
                if g.should_yield() { return; }
                continue;
            }
            0x635D => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.pc = 0x635E;
                if g.should_yield() { return; }
            }
            0x635E => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x6364;
                if g.should_yield() { return; }
            }
            0x6364 => {
                g.tick(16); g.push16(0x6367); g.pc = 0x7027; return;
            }
            0x6367 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6364;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x636A;
                if g.should_yield() { return; }
                continue;
            }
            0x636A => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x636B;
                if g.should_yield() { return; }
            }
            0x636B => {
                g.tick(12); g.set_hl(0xD0D6);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x6372;
                if g.should_yield() { return; }
            }
            0x6372 => {
                g.tick(12); g.set_hl(0xD0D6);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x63CD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x637B;
                if g.should_yield() { return; }
                continue;
            }
            0x637A => {
                g.tick(4);
                g.pc = 0x637B;
                if g.should_yield() { return; }
            }
            0x637B => {
                g.tick(12); g.a = g.read8(0xD062);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x63D0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6383;
                if g.should_yield() { return; }
                continue;
            }
            0x6383 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD015);
                g.tick(12); g.write8(0xCEEB, g.a);
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(12); g.write8(0xD015, g.a);
                g.tick(12); g.write8(0xCEED, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(12); g.a = g.read8(0xD014);
                g.tick(12); g.write8(0xCEEC, g.a);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(12); g.write8(0xD014, g.a);
                g.tick(12); g.write8(0xCEEE, g.a);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x63B5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x63A2;
                if g.should_yield() { return; }
                continue;
            }
            0x63A2 => {
                g.tick(12); g.a = g.read8(0xCEEC);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCEEB);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xD014);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCEED);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x63B5;
                if g.should_yield() { return; }
            }
            0x63B5 => {
                g.tick(12); g.set_hl(0xD022);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCEEA, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEE9, g.a);
                g.tick(12); g.set_hl(0xC45E);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF93, g.a);
                g.tick(8); g.a = 0x48;
                g.tick(16); g.push16(0x63CD); g.pc = 0x3EB4; return;
            }
            0x63CD => {
                g.tick(16);
                g.pc = 0x4E1F;
                return;
            }
            0x63D0 => {
                g.tick(12); g.set_hl(0x641E);
                g.tick(16); g.push16(0x63D6); g.pc = 0x3C36; return;
            }
            0x63D6 => {
                g.tick(12); g.set_de(0xCCD8);
                g.tick(12); g.set_bc(0xD067);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x63E7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x63E1;
                if g.should_yield() { return; }
                continue;
            }
            0x63E1 => {
                g.tick(12); g.set_de(0xCCD7);
                g.tick(12); g.set_bc(0xD062);
                g.pc = 0x63E7;
                if g.should_yield() { return; }
            }
            0x63E7 => {
                g.tick(12); g.set_hl(0xD0D6);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x63F2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x63EE;
                if g.should_yield() { return; }
                continue;
            }
            0x63EE => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x63F2;
                if g.should_yield() { return; }
                continue;
            }
            0x63F2 => {
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xEF; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x6423);
                g.tick(16); g.push16(0x63FC); g.pc = 0x3C36; return;
            }
            0x63FC => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(8); g.alu_xor(0x01);
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(12); g.set_hl(0x5929);
                g.tick(8); g.b = 0x1E;
                g.tick(16); g.push16(0x640A); g.pc = 0x3E84; return;
            }
            0x640A => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(8); g.alu_xor(0x01);
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(12); g.set_hl(0xCFD2);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6419;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6416;
                if g.should_yield() { return; }
                continue;
            }
            0x6416 => {
                g.tick(12); g.set_hl(0xCFCC);
                g.pc = 0x6419;
                if g.should_yield() { return; }
            }
            0x6419 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x4E1F;
                return;
            }
            0x6428 => {
                g.tick(12); g.set_hl(0xD067);
                g.tick(12); g.set_de(0xCD2E);
                g.tick(12); g.set_bc(0xCFCB);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x643F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6436;
                if g.should_yield() { return; }
                continue;
            }
            0x6436 => {
                g.tick(12); g.set_hl(0xD062);
                g.tick(12); g.set_de(0xCD1A);
                g.tick(12); g.set_bc(0xCFD1);
                g.pc = 0x643F;
                if g.should_yield() { return; }
            }
            0x643F => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6442;
                if g.should_yield() { return; }
                continue;
            }
            0x6442 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x0D);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6446;
                if g.should_yield() { return; }
                continue;
            }
            0x6446 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(8); g.alu_xor(0x01);
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x0A);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x646A);
                g.tick(16); g.push16(0x645A); g.pc = 0x3C36; return;
            }
            0x6458 => {
                g.tick(8); g.write8(g.hl(), 0x3C);
                g.pc = 0x645A;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_645a(g: &mut Gb) {
    loop {
        match g.pc {
            0x645A => {
                g.tick(16); g.push16(0x645D); g.pc = 0x73DE; return;
            }
            0x645D => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.a = 0x63;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(8); g.alu_xor(0x01);
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x646F => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.a = g.read8(0xCCF2);
                g.tick(12); g.set_hl(0xCCDC);
                g.tick(12); g.set_de(0xCFD1);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6486;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x647D;
                if g.should_yield() { return; }
                continue;
            }
            0x647D => {
                g.tick(12); g.a = g.read8(0xCCF1);
                g.tick(12); g.set_de(0xCFCB);
                g.tick(12); g.set_hl(0xCCDD);
                g.pc = 0x6486;
                if g.should_yield() { return; }
            }
            0x6486 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_cp(0x77);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x648E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x648B;
                if g.should_yield() { return; }
                continue;
            }
            0x648B => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x649B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x648E;
                if g.should_yield() { return; }
                continue;
            }
            0x648E => {
                g.tick(12); g.set_hl(0x6496);
                g.tick(16); g.push16(0x6494); g.pc = 0x3C36; return;
            }
            0x6494 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x649B => {
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0x4000);
                g.pc = 0x64A2;
                if g.should_yield() { return; }
            }
            0x649D => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0x4000);
                g.pc = 0x64A2;
                if g.should_yield() { return; }
            }
            0x64A2 => {
                g.tick(12); g.set_bc(0x0006);
                g.tick(16); g.push16(0x64A8); g.pc = 0x3A74; return;
            }
            0x64A8 => {
                g.tick(8); g.a = 0x0E;
                g.tick(16); g.push16(0x64AD); g.pc = 0x009D; return;
            }
            0x64AD => {
                g.tick(16); g.push16(0x64B0); g.pc = 0x64E5; return;
            }
            0x64B0 => {
                g.tick(16); g.push16(0x64B3); g.pc = 0x2F4D; return;
            }
            0x64B3 => {
                g.tick(16); g.push16(0x64B6); g.pc = 0x3813; return;
            }
            0x64B6 => {
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x64BA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(8); g.a = 0x76;
                g.tick(16); g.push16(0x64C3); g.pc = 0x7093; return;
            }
            0x64C3 => {
                g.tick(12); g.set_de(0xCFD1);
                g.tick(12); g.set_hl(0xCCDC);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x64D4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x64CE;
                if g.should_yield() { return; }
                continue;
            }
            0x64CE => {
                g.tick(12); g.set_de(0xCFCB);
                g.tick(12); g.set_hl(0xCCDD);
                g.pc = 0x64D4;
                if g.should_yield() { return; }
            }
            0x64D3 => {
                if g.flag_z() {
                    g.tick(16); g.push16(0x64D6); g.pc = 0x27CD; return;
                }
                g.tick(12);
                g.pc = 0x64D6;
                if g.should_yield() { return; }
                continue;
            }
            0x64D4 => {
                g.tick(16); g.push16(0x64D7); g.pc = 0x7027; return;
            }
            0x64D6 => {
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.pc = 0x64D7;
                if g.should_yield() { return; }
            }
            0x64D7 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x64D4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x64DA;
                if g.should_yield() { return; }
                continue;
            }
            0x64DA => {
                g.tick(8); g.alu_cp(0xA5);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x64D4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x64DE;
                if g.should_yield() { return; }
                continue;
            }
            0x64DE => {
                g.tick(8); g.alu_cp(0x76);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x64D4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x64E2;
                if g.should_yield() { return; }
                continue;
            }
            0x64E2 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x649B;
                if g.should_yield() { return; }
                continue;
            }
            0x64E5 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0xD02C);
                g.tick(12); g.set_de(0xD187);
                g.tick(12); g.a = g.read8(0xCC2E);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x64FC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x64F3;
                if g.should_yield() { return; }
                continue;
            }
            0x64F3 => {
                g.tick(12); g.set_hl(0xCFFD);
                g.tick(12); g.set_de(0xD8C0);
                g.tick(12); g.a = g.read8(0xCCE2);
                g.pc = 0x64FC;
                if g.should_yield() { return; }
            }
            0x64FC => {
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.a = g.read8(0xCC2F);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x650F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x650C;
                if g.should_yield() { return; }
                continue;
            }
            0x650C => {
                g.tick(12); g.a = g.read8(0xCFE7);
                g.pc = 0x650F;
                if g.should_yield() { return; }
            }
            0x650F => {
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x6515); g.pc = 0x3A74; return;
            }
            0x6515 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6517 => {
                g.tick(12); g.set_hl(0xD018);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(12); g.set_hl(0xCFE9);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(12); g.a = g.read8(0xCFD4);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.pc = 0x652C;
                if g.should_yield() { return; }
            }
            0x652C => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6540;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x652E;
                if g.should_yield() { return; }
                continue;
            }
            0x652E => {
                g.tick(12); g.set_hl(0xCFE9);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(12); g.set_hl(0xD018);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(12); g.a = g.read8(0xCFCE);
                g.tick(12); g.write8(0xD11D, g.a);
                g.pc = 0x6540;
                if g.should_yield() { return; }
            }
            0x6540 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x654B;
                    return;
                }
                g.tick(8);
                g.pc = 0x6546;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_6546(g: &mut Gb) {
    loop {
        match g.pc {
            0x6546 => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x654B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6549;
                if g.should_yield() { return; }
                continue;
            }
            0x6549 => {
                g.tick(12);
                g.pc = 0x6565;
                if g.should_yield() { return; }
                continue;
            }
            0x654B => {
                g.tick(12); g.set_hl(0xD0D7);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.c); g.c = v_r;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD0D6, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD0D7, g.a);
                g.tick(12); g.set_hl(0xD05A);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.pc = 0x6565;
                if g.should_yield() { return; }
            }
            0x6565 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0x65FA);
                g.pc = 0x656C;
                if g.should_yield() { return; }
            }
            0x656C => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65BA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6571;
                if g.should_yield() { return; }
                continue;
            }
            0x6571 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65B5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6574;
                if g.should_yield() { return; }
                continue;
            }
            0x6574 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x657D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6578;
                if g.should_yield() { return; }
                continue;
            }
            0x6578 => {
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x657D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x657B;
                if g.should_yield() { return; }
                continue;
            }
            0x657B => {
                g.tick(12);
                g.pc = 0x65B5;
                if g.should_yield() { return; }
                continue;
            }
            0x657D => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD05A);
                g.tick(8); g.alu_and(0x80);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(12); g.write8(0xD05A, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(12); g.set_hl(0xD0D6);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(16); g.push16(0x659C); g.pc = 0x38A5; return;
            }
            0x659C => {
                g.tick(8); g.a = 0x0A;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x65A5); g.pc = 0x38B2; return;
            }
            0x65A5 => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65B3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65AF;
                if g.should_yield() { return; }
                continue;
            }
            0x65AF => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD05E, g.a);
                g.pc = 0x65B3;
                if g.should_yield() { return; }
            }
            0x65B3 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x65B5;
                if g.should_yield() { return; }
            }
            0x65B5 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(16);
                g.pc = 0x656C;
                if g.should_yield() { return; }
                continue;
            }
            0x65BA => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x65BB => {
                g.tick(12); g.a = g.read8(0xCFCE);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_hl(0xD018);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(8); g.a = 0x10;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.set_hl(0x65FA);
                g.pc = 0x65CD;
                if g.should_yield() { return; }
            }
            0x65CD => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x65D1;
                if g.should_yield() { return; }
                continue;
            }
            0x65D1 => {
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65DD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65D4;
                if g.should_yield() { return; }
                continue;
            }
            0x65D4 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65E1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65D8;
                if g.should_yield() { return; }
                continue;
            }
            0x65D8 => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65E1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65DB;
                if g.should_yield() { return; }
                continue;
            }
            0x65DB => {
                g.tick(12);
                g.pc = 0x65DE;
                if g.should_yield() { return; }
                continue;
            }
            0x65DD => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x65DE;
                if g.should_yield() { return; }
            }
            0x65DE => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x65CD;
                if g.should_yield() { return; }
                continue;
            }
            0x65E1 => {
                g.tick(12); g.a = g.read8(0xD030);
                g.tick(8); g.alu_cp(0x2C);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65F5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65E8;
                if g.should_yield() { return; }
                continue;
            }
            0x65E8 => {
                g.tick(12); g.a = g.read8(0xCFE4);
                g.tick(8); g.alu_cp(0x78);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65F5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65EF;
                if g.should_yield() { return; }
                continue;
            }
            0x65EF => {
                g.tick(16); g.push16(0x65F2); g.pc = 0x7027; return;
            }
            0x65F2 => {
                g.tick(8); g.alu_cp(0x66);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x65F5;
                if g.should_yield() { return; }
                continue;
            }
            0x65F5 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x66E8 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.push16(0x66F1); g.pc = 0x0038; return;
            }
            0x66F1 => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(12); g.set_de(0xCFD2);
                g.tick(12); g.set_bc(0xCFE8);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6708;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x66FF;
                if g.should_yield() { return; }
                continue;
            }
            0x66FF => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(12); g.set_de(0xCFCC);
                g.tick(12); g.set_bc(0xD017);
                g.pc = 0x6708;
                if g.should_yield() { return; }
            }
            0x6708 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x08);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6713;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x670D;
                if g.should_yield() { return; }
                continue;
            }
            0x670D => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(8); g.alu_and(0x07);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x678F;
                    return;
                }
                g.tick(12);
                g.pc = 0x6713;
                if g.should_yield() { return; }
                continue;
            }
            0x6713 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x11);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6717;
                if g.should_yield() { return; }
                continue;
            }
            0x6717 => {
                g.tick(16); g.push16(0x671A); g.pc = 0x7B54; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_671a(g: &mut Gb) {
    loop {
        match g.pc {
            0x671A => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6726;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x671C;
                if g.should_yield() { return; }
                continue;
            }
            0x671C => {
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x678F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6721;
                if g.should_yield() { return; }
                continue;
            }
            0x6721 => {
                g.tick(8); g.alu_cp(0x08);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x678F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6726;
                if g.should_yield() { return; }
                continue;
            }
            0x6726 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x678F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x672B;
                if g.should_yield() { return; }
                continue;
            }
            0x672B => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6755;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6730;
                if g.should_yield() { return; }
                continue;
            }
            0x6730 => {
                g.tick(12); g.a = g.read8(0xCFD2);
                g.tick(8); g.alu_cp(0x12);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x674D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6737;
                if g.should_yield() { return; }
                continue;
            }
            0x6737 => {
                g.tick(8); g.alu_cp(0x1A);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6745;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x673B;
                if g.should_yield() { return; }
                continue;
            }
            0x673B => {
                g.tick(8); g.alu_cp(0x3A);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x674D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x673F;
                if g.should_yield() { return; }
                continue;
            }
            0x673F => {
                g.tick(8); g.alu_cp(0x42);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6745;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6743;
                if g.should_yield() { return; }
                continue;
            }
            0x6743 => {
                g.tick(12);
                g.pc = 0x674D;
                if g.should_yield() { return; }
                continue;
            }
            0x6745 => {
                g.tick(12); g.a = g.read8(0xD067);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x678F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x674D;
                if g.should_yield() { return; }
                continue;
            }
            0x674D => {
                g.tick(12); g.a = g.read8(0xD062);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6753;
                if g.should_yield() { return; }
                continue;
            }
            0x6753 => {
                g.tick(12);
                g.pc = 0x6778;
                if g.should_yield() { return; }
                continue;
            }
            0x6755 => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.tick(8); g.alu_cp(0x12);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6772;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x675C;
                if g.should_yield() { return; }
                continue;
            }
            0x675C => {
                g.tick(8); g.alu_cp(0x1A);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x676A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6760;
                if g.should_yield() { return; }
                continue;
            }
            0x6760 => {
                g.tick(8); g.alu_cp(0x3A);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6772;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6764;
                if g.should_yield() { return; }
                continue;
            }
            0x6764 => {
                g.tick(8); g.alu_cp(0x42);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x676A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6768;
                if g.should_yield() { return; }
                continue;
            }
            0x6768 => {
                g.tick(12);
                g.pc = 0x6772;
                if g.should_yield() { return; }
                continue;
            }
            0x676A => {
                g.tick(12); g.a = g.read8(0xD062);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x678F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6772;
                if g.should_yield() { return; }
                continue;
            }
            0x6772 => {
                g.tick(12); g.a = g.read8(0xD067);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6778;
                if g.should_yield() { return; }
                continue;
            }
            0x6778 => {
                g.tick(16); g.push16(0x677B); g.pc = 0x67AA; return;
            }
            0x677B => {
                g.tick(12); g.a = g.read8(0xCFD5);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6788;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6784;
                if g.should_yield() { return; }
                continue;
            }
            0x6784 => {
                g.tick(12); g.a = g.read8(0xCFCF);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x6788;
                if g.should_yield() { return; }
            }
            0x6788 => {
                g.tick(16); g.push16(0x678B); g.pc = 0x7027; return;
            }
            0x678B => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x678F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x678E;
                if g.should_yield() { return; }
                continue;
            }
            0x678E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x678F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xD0D6);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD05E, g.a);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x67A4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x679E;
                if g.should_yield() { return; }
                continue;
            }
            0x679E => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x67A4 => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x67AA => {
                g.tick(12); g.set_hl(0xCFD5);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.a = g.read8(0xCD1E);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCD33);
                g.tick(4); let v_t = g.a; g.c = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x67C5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x67BA;
                if g.should_yield() { return; }
                continue;
            }
            0x67BA => {
                g.tick(12); g.set_hl(0xCFCF);
                g.tick(12); g.a = g.read8(0xCD32);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCD1F);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x67C5;
                if g.should_yield() { return; }
            }
            0x67C5 => {
                g.tick(8); g.a = 0x0E;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.d = 0x02;
                g.pc = 0x67D4;
                if g.should_yield() { return; }
            }
            0x67D4 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0x7681);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_sla(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x67E6); g.pc = 0x38A5; return;
            }
            0x67E6 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x67EE); g.pc = 0x38B2; return;
            }
            0x67EE => {
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x67FD;
                    return;
                }
                g.tick(12);
                g.pc = 0x67F7;
                if g.should_yield() { return; }
                continue;
            }
            0x67F7 => {
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF98, g.a);
                g.pc = 0x67FD;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

