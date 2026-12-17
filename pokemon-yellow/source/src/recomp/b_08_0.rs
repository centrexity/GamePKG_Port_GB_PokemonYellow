// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x08 (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_08_41cf(g: &mut Gb) {
    loop {
        match g.pc {
            0x41CF => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(8); g.b = 0xAF;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.h; g.alu_and(v_t);
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_xor(v_t);
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x531E => {
                g.tick(12); g.a = g.read8(0xD082);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x534B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5325;
                if g.should_yield() { return; }
                continue;
            }
            0x5325 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5328;
                if g.should_yield() { return; }
                continue;
            }
            0x5328 => {
                g.tick(8); g.alu_and(0x7F);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5333;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x532C;
                if g.should_yield() { return; }
                continue;
            }
            0x532C => {
                g.tick(16); g.push16(0x532F); g.pc = 0x5357; return;
            }
            0x532F => {
                g.tick(8); g.a = 0x1E;
                g.tick(12);
                g.pc = 0x5345;
                if g.should_yield() { return; }
                continue;
            }
            0x5333 => {
                g.tick(8); g.alu_cp(0x14);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x533A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5337;
                if g.should_yield() { return; }
                continue;
            }
            0x5337 => {
                g.tick(16); g.push16(0x533A); g.pc = 0x535C; return;
            }
            0x533A => {
                g.tick(8); g.a = 0x86;
                g.tick(12); g.write8(0xC02A, g.a);
                g.tick(12); g.a = g.read8(0xD082);
                g.tick(8); g.alu_and(0x7F);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.pc = 0x5345;
                if g.should_yield() { return; }
            }
            0x5345 => {
                g.tick(8);
                g.a = g.a | 0x80;
                g.tick(12); g.write8(0xD082, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x534B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD082, g.a);
                g.tick(12); g.write8(0xC02A, g.a);
                g.tick(12); g.set_de(0x5374);
                g.tick(12);
                g.pc = 0x535F;
                if g.should_yield() { return; }
                continue;
            }
            0x5357 => {
                g.tick(12); g.set_de(0x536C);
                g.tick(12);
                g.pc = 0x535F;
                if g.should_yield() { return; }
                continue;
            }
            0x535C => {
                g.tick(12); g.set_de(0x5370);
                g.pc = 0x535F;
                if g.should_yield() { return; }
            }
            0x535F => {
                g.tick(12); g.set_hl(0xFF10);
                g.tick(8); g.c = 0x05;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x5365;
                if g.should_yield() { return; }
            }
            0x5365 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5365;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x536B;
                if g.should_yield() { return; }
                continue;
            }
            0x536B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5759 => {
                g.tick(12); g.set_hl(0xD172);
                g.tick(12); g.set_bc(0x002C);
                g.tick(12);
                g.pc = 0x5767;
                if g.should_yield() { return; }
                continue;
            }
            0x5767 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x576D); g.pc = 0x3A74; return;
            }
            0x576D => {
                g.tick(8); g.b = 0x04;
                g.pc = 0x576F;
                if g.should_yield() { return; }
            }
            0x576F => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0x5783);
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x577B); g.pc = 0x3DA7; return;
            }
            0x577B => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x577E;
                if g.should_yield() { return; }
                continue;
            }
            0x577E => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x576F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5781;
                if g.should_yield() { return; }
                continue;
            }
            0x5781 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x57CC => {
                g.tick(16); g.push16(0x57CF); g.pc = 0x3AAB; return;
            }
            0x57CF => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57DC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57D3;
                if g.should_yield() { return; }
                continue;
            }
            0x57D3 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57DE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57D9;
                if g.should_yield() { return; }
                continue;
            }
            0x57D9 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57E0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57DC;
                if g.should_yield() { return; }
                continue;
            }
            0x57DC => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x57DE => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x57E0 => {
                g.tick(16); g.push16(0x57E3); g.pc = 0x370F; return;
            }
            0x57E3 => {
                g.tick(12); g.a = g.read8(0xCCD3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = 0x00;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57ED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57EB;
                if g.should_yield() { return; }
                continue;
            }
            0x57EB => {
                g.tick(8); g.a = 0x02;
                g.pc = 0x57ED;
                if g.should_yield() { return; }
            }
            0x57ED => {
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(8); g.a = 0x36;
                g.tick(16); g.push16(0x57F5); g.pc = 0x3EB4; return;
            }
            0x57F5 => {
                g.tick(8); g.a = 0x37;
                g.tick(16); g.push16(0x57FA); g.pc = 0x3EB4; return;
            }
            0x57F9 => {
                g.tick(8); g.a = 0xCD;
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.pc = 0x57FD;
                return;
            }
            0x57FA => {
                g.tick(16); g.push16(0x57FD); g.pc = 0x371B; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_08_57fd(g: &mut Gb) {
    loop {
        match g.pc {
            0x57FD => {
                g.tick(16); g.push16(0x5800); g.pc = 0x2F83; return;
            }
            0x5800 => {
                g.tick(16); g.push16(0x5803); g.pc = 0x3E03; return;
            }
            0x5803 => {
                g.tick(16); g.push16(0x5806); g.pc = 0x1E6F; return;
            }
            0x5806 => {
                g.tick(12);
                g.pc = 0x57CC;
                return;
            }
            0x5867 => {
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x586C;
                if g.should_yield() { return; }
                continue;
            }
            0x586C => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x0C);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5872;
                if g.should_yield() { return; }
                continue;
            }
            0x5872 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0xEF);
                g.tick(8); g.a = 0x02;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x587C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x587B;
                if g.should_yield() { return; }
                continue;
            }
            0x587B => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x587C;
                if g.should_yield() { return; }
            }
            0x587C => {
                g.tick(12); g.write8(0xD12A, g.a);
                g.tick(16); g.push16(0x5882); g.pc = 0x3C29; return;
            }
            0x5882 => {
                g.tick(8); g.a = 0x24;
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x5887 => {
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x588C;
                if g.should_yield() { return; }
                continue;
            }
            0x588C => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x08);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5892;
                if g.should_yield() { return; }
                continue;
            }
            0x5892 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0xEF);
                g.tick(8); g.a = 0x02;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x589C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x589B;
                if g.should_yield() { return; }
                continue;
            }
            0x589B => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x589C;
                if g.should_yield() { return; }
            }
            0x589C => {
                g.tick(12); g.write8(0xD12A, g.a);
                g.tick(16); g.push16(0x58A2); g.pc = 0x3C29; return;
            }
            0x58A2 => {
                g.tick(8); g.a = 0x24;
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x58BB => {
                g.tick(12); g.write8(0xC001, g.a);
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x593C;
                    return;
                }
                g.tick(12);
                g.pc = 0x58C6;
                if g.should_yield() { return; }
                continue;
            }
            0x58C6 => {
                g.tick(8); g.alu_cp(0xE9);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x58DB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x58CB;
                if g.should_yield() { return; }
                continue;
            }
            0x58CB => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x58DB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x58CE;
                if g.should_yield() { return; }
                continue;
            }
            0x58CE => {
                g.tick(8); g.alu_cp(0xFE);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58D5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58D2;
                if g.should_yield() { return; }
                continue;
            }
            0x58D2 => {
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x58DB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x58D5;
                if g.should_yield() { return; }
                continue;
            }
            0x58D5 => {
                g.tick(16); g.push16(0x58D8); g.pc = 0x22AA; return;
            }
            0x58D8 => {
                g.tick(16);
                g.pc = 0x5940;
                return;
            }
            0x58DB => {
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
                g.pc = 0x58F4;
                if g.should_yield() { return; }
            }
            0x58F4 => {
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
                    g.pc = 0x5930;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5913;
                if g.should_yield() { return; }
                continue;
            }
            0x5913 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.alu_cp(0x07);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5927;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5918;
                if g.should_yield() { return; }
                continue;
            }
            0x5918 => {
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(8); g.alu_cp(0x14);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5920;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x591F;
                if g.should_yield() { return; }
                continue;
            }
            0x591F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5920 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x14);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5930;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5925;
                if g.should_yield() { return; }
                continue;
            }
            0x5925 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5930;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5927;
                if g.should_yield() { return; }
                continue;
            }
            0x5927 => {
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5930;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x592D;
                if g.should_yield() { return; }
                continue;
            }
            0x592D => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5930;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x592F;
                if g.should_yield() { return; }
                continue;
            }
            0x592F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5930 => {
                g.tick(16); g.push16(0x5933); g.pc = 0x22C0; return;
            }
            0x5933 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5940;
                    return;
                }
                g.tick(12);
                g.pc = 0x5938;
                if g.should_yield() { return; }
                continue;
            }
            0x5938 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(16);
                g.pc = 0x58F4;
                if g.should_yield() { return; }
                continue;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_08_593c(g: &mut Gb) {
    loop {
        match g.pc {
            0x593C => {
                g.tick(16); g.push16(0x593F); g.pc = 0x22D6; return;
            }
            0x593F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5940 => {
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
                g.pc = 0x5962;
                if g.should_yield() { return; }
            }
            0x5962 => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x596A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5965;
                if g.should_yield() { return; }
                continue;
            }
            0x5965 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x5962;
                if g.should_yield() { return; }
                continue;
            }
            0x596A => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_cp(0x03);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x597A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5974;
                if g.should_yield() { return; }
                continue;
            }
            0x5974 => {
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.pc = 0x597A;
                if g.should_yield() { return; }
            }
            0x597A => {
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
                    g.pc = 0x5962;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x599A;
                if g.should_yield() { return; }
                continue;
            }
            0x599A => {
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(8); g.alu_cp(0x14);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x59A3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59A1;
                if g.should_yield() { return; }
                continue;
            }
            0x59A1 => {
                g.tick(12);
                g.pc = 0x59CD;
                if g.should_yield() { return; }
                continue;
            }
            0x59A3 => {
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(8); g.alu_cp(0x86);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59CD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59AA;
                if g.should_yield() { return; }
                continue;
            }
            0x59AA => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x59AE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59AC;
                if g.should_yield() { return; }
                continue;
            }
            0x59AC => {
                g.tick(12);
                g.pc = 0x59CD;
                if g.should_yield() { return; }
                continue;
            }
            0x59AE => {
                g.tick(12); g.set_hl(0xC02A);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC012);
                g.tick(12); g.set_de(0x59CE);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xC005);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59CD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59C4;
                if g.should_yield() { return; }
                continue;
            }
            0x59C4 => {
                g.tick(8); g.a = g.read8(0xFF24);
                g.tick(12); g.write8(0xC005, g.a);
                g.tick(8); g.a = 0x77;
                g.tick(8); g.write8(0xFF24, g.a);
                g.pc = 0x59CD;
                if g.should_yield() { return; }
            }
            0x59CD => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59CF => {
                g.tick(8); g.a = 0x9A;
                g.tick(16); g.push16(0x59D4); g.pc = 0x3736; return;
            }
            0x59D4 => {
                g.tick(12); g.set_hl(0xC00E);
                g.tick(12); g.set_de(0x59EB);
                g.tick(16); g.push16(0x59DD); g.pc = 0x59E6; return;
            }
            0x59DD => {
                g.tick(12); g.set_de(0x59EE);
                g.tick(16); g.push16(0x59E3); g.pc = 0x59E6; return;
            }
            0x59E3 => {
                g.tick(12); g.set_de(0x444B);
                g.pc = 0x59E6;
                if g.should_yield() { return; }
            }
            0x59E6 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59F8 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC000, g.a);
                g.tick(12); g.write8(0xC003, g.a);
                g.tick(12); g.write8(0xC0E9, g.a);
                g.tick(12); g.write8(0xC0E6, g.a);
                g.tick(12); g.write8(0xC0E7, g.a);
                g.tick(8); g.d = 0x08;
                g.tick(12); g.set_hl(0xC016);
                g.tick(16); g.push16(0x5A10); g.pc = 0x5B94; return;
            }
            0x5A10 => {
                g.tick(12); g.set_hl(0xC006);
                g.tick(16); g.push16(0x5A16); g.pc = 0x5B94; return;
            }
            0x5A16 => {
                g.tick(8); g.d = 0x04;
                g.tick(12); g.set_hl(0xC026);
                g.tick(16); g.push16(0x5A1E); g.pc = 0x5B94; return;
            }
            0x5A1E => {
                g.tick(12); g.set_hl(0xC02E);
                g.tick(16); g.push16(0x5A24); g.pc = 0x5B94; return;
            }
            0x5A24 => {
                g.tick(12); g.set_hl(0xC03E);
                g.tick(16); g.push16(0x5A2A); g.pc = 0x5B94; return;
            }
            0x5A2A => {
                g.tick(12); g.set_hl(0xC046);
                g.tick(16); g.push16(0x5A30); g.pc = 0x5B94; return;
            }
            0x5A30 => {
                g.tick(12); g.set_hl(0xC04E);
                g.tick(16); g.push16(0x5A36); g.pc = 0x5B94; return;
            }
            0x5A36 => {
                g.tick(12); g.set_hl(0xC056);
                g.tick(16); g.push16(0x5A3C); g.pc = 0x5B94; return;
            }
            0x5A3C => {
                g.tick(12); g.set_hl(0xC05E);
                g.tick(16); g.push16(0x5A42); g.pc = 0x5B94; return;
            }
            0x5A42 => {
                g.tick(12); g.set_hl(0xC066);
                g.tick(16); g.push16(0x5A48); g.pc = 0x5B94; return;
            }
            0x5A48 => {
                g.tick(12); g.set_hl(0xC06E);
                g.tick(16); g.push16(0x5A4E); g.pc = 0x5B94; return;
            }
            0x5A4E => {
                g.tick(12); g.set_hl(0xC036);
                g.tick(16); g.push16(0x5A54); g.pc = 0x5B94; return;
            }
            0x5A54 => {
                g.tick(12); g.set_hl(0xC076);
                g.tick(16); g.push16(0x5A5A); g.pc = 0x5B94; return;
            }
            0x5A5A => {
                g.tick(12); g.set_hl(0xC07E);
                g.tick(16); g.push16(0x5A60); g.pc = 0x5B94; return;
            }
            0x5A60 => {
                g.tick(12); g.set_hl(0xC086);
                g.tick(16); g.push16(0x5A66); g.pc = 0x5B94; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_08_5a66(g: &mut Gb) {
    loop {
        match g.pc {
            0x5A66 => {
                g.tick(12); g.set_hl(0xC08E);
                g.tick(16); g.push16(0x5A6C); g.pc = 0x5B94; return;
            }
            0x5A6C => {
                g.tick(12); g.set_hl(0xC096);
                g.tick(16); g.push16(0x5A72); g.pc = 0x5B94; return;
            }
            0x5A72 => {
                g.tick(12); g.set_hl(0xC09E);
                g.tick(16); g.push16(0x5A78); g.pc = 0x5B94; return;
            }
            0x5A78 => {
                g.tick(12); g.set_hl(0xC0A6);
                g.tick(16); g.push16(0x5A7E); g.pc = 0x5B94; return;
            }
            0x5A7E => {
                g.tick(12); g.set_hl(0xC0AE);
                g.tick(16); g.push16(0x5A84); g.pc = 0x5B94; return;
            }
            0x5A84 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.set_hl(0xC0BE);
                g.tick(16); g.push16(0x5A8C); g.pc = 0x5B94; return;
            }
            0x5A8C => {
                g.tick(12); g.set_hl(0xC0B6);
                g.tick(16); g.push16(0x5A92); g.pc = 0x5B94; return;
            }
            0x5A92 => {
                g.tick(12); g.set_hl(0xC0C6);
                g.tick(16); g.push16(0x5A98); g.pc = 0x5B94; return;
            }
            0x5A98 => {
                g.tick(12); g.write8(0xC0E8, g.a);
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xC004, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF24, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(8); g.write8(0xFF10, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(8); g.write8(0xFF25, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF1A, g.a);
                g.tick(8); g.a = 0x80;
                g.tick(8); g.write8(0xFF1A, g.a);
                g.tick(8); g.a = 0x77;
                g.tick(8); g.write8(0xFF24, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5AB7 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_hl(0xC016);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC006);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.set_hl(0xC026);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC03E);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC046);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC04E);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC056);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC05E);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC066);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC06E);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC076);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC07E);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC086);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC08E);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC096);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC09E);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC0A6);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC0AE);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC036);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.set_hl(0xC0BE);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC0B6);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC0C6);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5B3A;
                if g.should_yield() { return; }
                continue;
            }
            0x5B3A => {
                g.tick(8); g.a = 0x08;
                g.tick(8); g.write8(0xFF10, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B3F => {
                g.tick(8); g.a = 0x80;
                g.tick(8); g.write8(0xFF26, g.a);
                g.tick(8); g.write8(0xFF1A, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF25, g.a);
                g.tick(8); g.write8(0xFF1C, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(8); g.write8(0xFF10, g.a);
                g.tick(8); g.write8(0xFF12, g.a);
                g.tick(8); g.write8(0xFF17, g.a);
                g.tick(8); g.write8(0xFF21, g.a);
                g.tick(8); g.a = 0x40;
                g.tick(8); g.write8(0xFF14, g.a);
                g.tick(8); g.write8(0xFF19, g.a);
                g.tick(8); g.write8(0xFF23, g.a);
                g.tick(8); g.a = 0x77;
                g.tick(8); g.write8(0xFF24, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC000, g.a);
                g.tick(12); g.write8(0xC003, g.a);
                g.tick(12); g.write8(0xC002, g.a);
                g.tick(12); g.write8(0xC0E9, g.a);
                g.tick(12); g.write8(0xC0EB, g.a);
                g.tick(12); g.write8(0xC0E6, g.a);
                g.tick(12); g.write8(0xC0E7, g.a);
                g.tick(8); g.d = 0xB0;
                g.tick(12); g.set_hl(0xC006);
                g.tick(16); g.push16(0x5B7E); g.pc = 0x5B94; return;
            }
            0x5B7E => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.d = 0x18;
                g.tick(12); g.set_hl(0xC0B6);
                g.tick(16); g.push16(0x5B88); g.pc = 0x5B94; return;
            }
            0x5B88 => {
                g.tick(12); g.write8(0xC0E8, g.a);
                g.tick(12); g.write8(0xC0EA, g.a);
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xC004, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B94 => {
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.pc = 0x5B95;
                if g.should_yield() { return; }
            }
            0x5B95 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B95;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B99;
                if g.should_yield() { return; }
                continue;
            }
            0x5B99 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

