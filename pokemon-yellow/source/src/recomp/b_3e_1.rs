// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x3E (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_3e_610a(g: &mut Gb) {
    loop {
        match g.pc {
            0x610A => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.b = 0x04;
                g.tick(8); g.alu_cp(0x07);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12); g.write8(0x0904, (g.sp & 0xFF) as u8); g.write8(0x0905, (g.sp >> 8) as u8);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.alu_cp(0x0A);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x611A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x611B;
                if g.should_yield() { return; }
                continue;
            }
            0x6111 => {
                g.tick(4); g.op_rlca();
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12); g.write8(0x0904, (g.sp & 0xFF) as u8); g.write8(0x0905, (g.sp >> 8) as u8);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.alu_cp(0x0A);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x611A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x611B;
                if g.should_yield() { return; }
                continue;
            }
            0x6118 => {
                g.tick(4); g.a = g.read8(g.bc());
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x611A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x611B;
                if g.should_yield() { return; }
                continue;
            }
            0x611A => {
                g.tick(8); g.push16(0x611B); g.pc = 0x0038; return;
            }
            0x611B => {
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x611D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x611E;
                if g.should_yield() { return; }
                continue;
            }
            0x611D => {
                g.tick(8); g.push16(0x611E); g.pc = 0x0038; return;
            }
            0x611E => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6120;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6121;
                if g.should_yield() { return; }
                continue;
            }
            0x6120 => {
                g.tick(8); g.push16(0x6121); g.pc = 0x0038; return;
            }
            0x6121 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6123;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6124;
                if g.should_yield() { return; }
                continue;
            }
            0x6123 => {
                g.tick(8); g.push16(0x6124); g.pc = 0x0038; return;
            }
            0x6124 => {
                g.tick(8); g.c = 0x20;
                g.tick(8); g.push16(0x6127); g.pc = 0x0038; return;
            }
            0x6127 => {
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rra();
                g.tick(12); g.set_de(0x0F02);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(12); g.set_de(0x0F02);
                g.tick(4); g.op_rra();
                g.tick(12); g.set_de(0x0F02);
                g.tick(4); g.op_rla();
                g.tick(4); g.do_stop(); g.pc = 0x6137; return;
            }
            0x6137 => {
                g.tick(8); g.push16(0x6138); g.pc = 0x0038; return;
            }
            0x6138 => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.alu_cp(0x00);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4); let v_t = g.d; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(8); g.c = 0x8F;
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(12); g.set_bc(0x0062);
                g.tick(12); g.set_bc(0x0662);
                g.tick(12); g.set_bc(0xC662);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4);
                g.tick(8); g.push16(0x6169); g.pc = 0x0030; return;
            }
            0x6169 => {
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(8); g.a = g.read8(0xFF08);
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.pc = 0x616D;
                return;
            }
            0x7B5A => {
                g.tick(12); g.set_hl(0xC508);
                g.tick(12); g.set_bc(0x00C8);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x7B64); g.pc = 0x166E; return;
            }
            0x7B64 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7B65 => {
                g.tick(12); g.set_hl(0xC51C);
                g.tick(8); g.e = 0x0A;
                g.pc = 0x7B6A;
                if g.should_yield() { return; }
            }
            0x7B6A => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7B7C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7B6E;
                if g.should_yield() { return; }
                continue;
            }
            0x7B6E => {
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x7B75); g.pc = 0x7D61; return;
            }
            0x7B75 => {
                g.tick(16); g.push16(0x7B78); g.pc = 0x7BFE; return;
            }
            0x7B78 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7B92;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7B7C;
                if g.should_yield() { return; }
                continue;
            }
            0x7B7C => {
                g.tick(12); g.set_bc(0x0010);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7B6A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7B83;
                if g.should_yield() { return; }
                continue;
            }
            0x7B83 => {
                g.tick(12); g.a = g.read8(0xC5BD);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.h = 0xC3;
                g.pc = 0x7B89;
                if g.should_yield() { return; }
            }
            0x7B89 => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.alu_cp(0xA0);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7B92;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7B8E;
                if g.should_yield() { return; }
                continue;
            }
            0x7B8E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12);
                g.pc = 0x7B89;
                if g.should_yield() { return; }
                continue;
            }
            0x7B92 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7B93 => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_hl(0xC51C);
                g.tick(8); g.e = 0x0A;
                g.pc = 0x7B9A;
                if g.should_yield() { return; }
            }
            0x7B9A => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7BA9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7B9E;
                if g.should_yield() { return; }
                continue;
            }
            0x7B9E => {
                g.tick(12); g.set_bc(0x0010);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7B9A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7BA5;
                if g.should_yield() { return; }
                continue;
            }
            0x7BA5 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7BA9 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(12); g.set_hl(0xC5BC);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.a = g.read8(0xC5C0);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xC5C1);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(12); g.set_hl(0x0000);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xC5BC);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.set_hl(0x0004);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7BE8 => {
                g.tick(12); g.set_hl(0x0000);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7BEF => {
                g.tick(12); g.set_hl(0xC51C);
                g.tick(8); g.e = 0x0A;
                g.pc = 0x7BF4;
                if g.should_yield() { return; }
            }
            0x7BF4 => {
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(12); g.set_bc(0x0010);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7BF4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7BFD;
                if g.should_yield() { return; }
                continue;
            }
            0x7BFD => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3e_7bfe(g: &mut Gb) {
    loop {
        match g.pc {
            0x7BFE => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC5C8, g.a);
                g.tick(12); g.set_hl(0x0003);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xC5C9, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xC5CA, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xC5CB, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xC5CC, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xC5CD, g.a);
                g.tick(16); g.push16(0x7C1D); g.pc = 0x7CEC; return;
            }
            0x7C1D => {
                g.tick(8); g.alu_cp(0xFD);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7C8D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7C21;
                if g.should_yield() { return; }
                continue;
            }
            0x7C21 => {
                g.tick(8); g.alu_cp(0xFC);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7C8A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7C25;
                if g.should_yield() { return; }
                continue;
            }
            0x7C25 => {
                g.tick(16); g.push16(0x7C28); g.pc = 0x7CC5; return;
            }
            0x7C28 => {
                g.tick(12); g.a = g.read8(0xC5C9);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(12); g.write8(0xC5C9, g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xC5BD);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0xC3;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x7C3C;
                if g.should_yield() { return; }
            }
            0x7C3C => {
                g.tick(12); g.a = g.read8(0xC5CB);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xC5CD);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xC5CE);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16); g.push16(0x7C4D); g.pc = 0x7C92; return;
            }
            0x7C4D => {
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xC5CA);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xC5CC);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xC5CF);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16); g.push16(0x7C62); g.pc = 0x7CA2; return;
            }
            0x7C62 => {
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xC5C9);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(16); g.push16(0x7C70); g.pc = 0x7CB2; return;
            }
            0x7C70 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xC634);
                g.tick(8); g.alu_cp(0x07);
                g.tick(4); let v_t = g.b; g.a = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7C7A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7C79;
                if g.should_yield() { return; }
                continue;
            }
            0x7C79 => {
                g.tick(4); g.write8(g.de(), g.a);
                g.pc = 0x7C7A;
                if g.should_yield() { return; }
            }
            0x7C7A => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12); g.write8(0xC5BD, g.a);
                g.tick(8); g.alu_cp(0xA0);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7C8F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7C84;
                if g.should_yield() { return; }
                continue;
            }
            0x7C84 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7C3C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7C87;
                if g.should_yield() { return; }
                continue;
            }
            0x7C87 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12);
                g.pc = 0x7C8D;
                if g.should_yield() { return; }
                continue;
            }
            0x7C8A => {
                g.tick(16); g.push16(0x7C8D); g.pc = 0x7BE8; return;
            }
            0x7C8D => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7C8F => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7C92 => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.set_hl(0xC5C8);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7CA0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7C9B;
                if g.should_yield() { return; }
                continue;
            }
            0x7C9B => {
                g.tick(8); g.alu_add(0x08);
                g.tick(8); g.alu_xor(0xFF);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x7CA0;
                if g.should_yield() { return; }
            }
            0x7CA0 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7CA2 => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.set_hl(0xC5C8);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7CB0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7CAB;
                if g.should_yield() { return; }
                continue;
            }
            0x7CAB => {
                g.tick(8); g.alu_add(0x08);
                g.tick(8); g.alu_xor(0xFF);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x7CB0;
                if g.should_yield() { return; }
            }
            0x7CB0 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7CB2 => {
                g.tick(12); g.a = g.read8(0xC5C8);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_xor(v_t);
                g.tick(8); g.alu_and(0xE0);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x10);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7CC2;
                if g.should_yield() { return; }
                continue;
            }
            0x7CC2 => {
                g.tick(8); g.alu_or(0x04);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7CC5 => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.a = g.read8(0xC5C6);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xC5C7);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7CEC => {
                g.tick(12); g.set_hl(0x0008);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7CFC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7CF4;
                if g.should_yield() { return; }
                continue;
            }
            0x7CF4 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(16); g.push16(0x7CF8); g.pc = 0x7D43; return;
            }
            0x7CF8 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(g.af());
                g.tick(12);
                g.pc = 0x7D1D;
                if g.should_yield() { return; }
                continue;
            }
            0x7CFC => {
                g.tick(12); g.set_hl(0x000A);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(16); g.push16(0x7D04); g.pc = 0x7D43; return;
            }
            0x7D04 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFE);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7D35;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7D09;
                if g.should_yield() { return; }
                continue;
            }
            0x7D09 => {
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7D27;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7D0D;
                if g.should_yield() { return; }
                continue;
            }
            0x7D0D => {
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.alu_and(0x3F);
                g.tick(12); g.set_hl(0x0009);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(12); g.set_hl(0x0008);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x7D1D;
                if g.should_yield() { return; }
            }
            0x7D1D => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0xC0);
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(12); g.write8(0xC5C8, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7D27 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0x0008);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x000A);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(12);
                g.pc = 0x7CEC;
                if g.should_yield() { return; }
                continue;
            }
            0x7D35 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0x0008);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0x000A);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x7CEC;
                if g.should_yield() { return; }
                continue;
            }
            0x7D43 => {
                g.tick(12); g.set_hl(0x0001);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.a = g.read8(0xC5C2);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xC5C3);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(12); g.set_hl(0x000A);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(8); g.h = 0x00;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3e_7d61(g: &mut Gb) {
    loop {
        match g.pc {
            0x7D61 => {
                g.tick(12); g.set_hl(0x0002);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.a = g.read8(0xC5C4);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xC5C5);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); g.pc = g.hl(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

