// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x1C (part 3).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_1c_619d(g: &mut Gb) {
    loop {
        match g.pc {
            0x619D => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.e = 0x0A;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x61A4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x61A2;
                if g.should_yield() { return; }
                continue;
            }
            0x61A2 => {
                g.tick(8); g.e = 0x0F;
                g.pc = 0x61A4;
                if g.should_yield() { return; }
            }
            0x61A4 => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0xCF36);
                g.tick(12); g.set_bc(0x0006);
                g.tick(12); g.a = g.read8(0xCF2C);
                g.tick(16); g.push16(0x61B1); g.pc = 0x3A74; return;
            }
            0x61B1 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x61B4 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFF8, g.a);
                g.tick(16); g.push16(0x61BB); g.pc = 0x61BF; return;
            }
            0x61BB => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFF8, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x61BF => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x07);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x61C3;
                if g.should_yield() { return; }
                continue;
            }
            0x61C3 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x61C4;
                if g.should_yield() { return; }
            }
            0x61C4 => {
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF00, g.a);
                g.tick(8); g.a = 0x30;
                g.tick(8); g.write8(0xFF00, g.a);
                g.tick(8); g.b = 0x10;
                g.pc = 0x61CE;
                if g.should_yield() { return; }
            }
            0x61CE => {
                g.tick(8); g.e = 0x08;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.pc = 0x61D2;
                if g.should_yield() { return; }
            }
            0x61D2 => {
                g.tick(8);
                let v_t = g.d; g.cb_bit(0, v_t);
                g.tick(8); g.a = 0x10;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x61DA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x61D8;
                if g.should_yield() { return; }
                continue;
            }
            0x61D8 => {
                g.tick(8); g.a = 0x20;
                g.pc = 0x61DA;
                if g.should_yield() { return; }
            }
            0x61DA => {
                g.tick(8); g.write8(0xFF00, g.a);
                g.tick(8); g.a = 0x30;
                g.tick(8); g.write8(0xFF00, g.a);
                g.tick(8);
                let v_r = g.cb_rr(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x61D2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x61E5;
                if g.should_yield() { return; }
                continue;
            }
            0x61E5 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x61CE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x61E8;
                if g.should_yield() { return; }
                continue;
            }
            0x61E8 => {
                g.tick(8); g.a = 0x20;
                g.tick(8); g.write8(0xFF00, g.a);
                g.tick(8); g.a = 0x30;
                g.tick(8); g.write8(0xFF00, g.a);
                g.tick(16); g.push16(0x61F3); g.pc = 0x631C; return;
            }
            0x61F3 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x61F6;
                if g.should_yield() { return; }
                continue;
            }
            0x61F6 => {
                g.tick(12);
                g.pc = 0x61C4;
                if g.should_yield() { return; }
                continue;
            }
            0x61F8 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF1A, g.a);
                g.tick(16); g.push16(0x61FF); g.pc = 0x626D; return;
            }
            0x61FF => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x620C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6201;
                if g.should_yield() { return; }
                continue;
            }
            0x6201 => {
                g.tick(8); g.a = g.read8(0xFFFE);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x620B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6206;
                if g.should_yield() { return; }
                continue;
            }
            0x6206 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF1A, g.a);
                g.pc = 0x620B;
                if g.should_yield() { return; }
            }
            0x620B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x620C => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF1A, g.a);
                g.tick(4); g.ime = false; g.ime_delay = 0;
                g.tick(16); g.push16(0x6215); g.pc = 0x6247; return;
            }
            0x6215 => {
                g.tick(4); if !g.ime { g.ime_delay = 1; }
                g.tick(8); g.a = 0x01;
                g.pc = 0x6218; if g.should_yield() { return; }
                g.tick(12); g.write8(0xCF2C, g.a);
                g.tick(12); g.set_de(0x6861);
                g.tick(12); g.set_hl(0x74B9);
                g.tick(16); g.push16(0x6224); g.pc = 0x62D7; return;
            }
            0x6224 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF2C, g.a);
                g.tick(12); g.set_de(0x6871);
                g.tick(12); g.set_hl(0x6C39);
                g.tick(16); g.push16(0x6231); g.pc = 0x62D7; return;
            }
            0x6231 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF2C, g.a);
                g.tick(12); g.set_de(0x6831);
                g.tick(12); g.set_hl(0x69B9);
                g.tick(16); g.push16(0x623E); g.pc = 0x62D7; return;
            }
            0x623E => {
                g.tick(16); g.push16(0x6241); g.pc = 0x1DC6; return;
            }
            0x6241 => {
                g.tick(12); g.set_hl(0x6891);
                g.tick(16);
                g.pc = 0x61B4;
                if g.should_yield() { return; }
                continue;
            }
            0x6247 => {
                g.tick(12); g.set_hl(0x625B);
                g.tick(8); g.c = 0x09;
                g.pc = 0x624C;
                if g.should_yield() { return; }
            }
            0x624C => {
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(16); g.push16(0x6254); g.pc = 0x61B4; return;
            }
            0x6254 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x624C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x625A;
                if g.should_yield() { return; }
                continue;
            }
            0x625A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x626D => {
                g.tick(12); g.set_hl(0x6851);
                g.tick(16); g.push16(0x6273); g.pc = 0x61B4; return;
            }
            0x6273 => {
                g.tick(16); g.push16(0x6276); g.pc = 0x631C; return;
            }
            0x6276 => {
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x62C9;
                    return;
                }
                g.tick(8);
                g.pc = 0x627E;
                if g.should_yield() { return; }
                continue;
            }
            0x627E => {
                g.tick(8); g.a = 0x20;
                g.tick(8); g.write8(0xFF00, g.a);
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(16); g.push16(0x6289); g.pc = 0x631C; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_6289(g: &mut Gb) {
    loop {
        match g.pc {
            0x6289 => {
                g.tick(16); g.push16(0x628C); g.pc = 0x631C; return;
            }
            0x628C => {
                g.tick(8); g.a = 0x30;
                g.tick(8); g.write8(0xFF00, g.a);
                g.tick(16); g.push16(0x6293); g.pc = 0x631C; return;
            }
            0x6293 => {
                g.tick(16); g.push16(0x6296); g.pc = 0x631C; return;
            }
            0x6296 => {
                g.tick(8); g.a = 0x10;
                g.tick(8); g.write8(0xFF00, g.a);
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(16); g.push16(0x62A9); g.pc = 0x631C; return;
            }
            0x62A9 => {
                g.tick(16); g.push16(0x62AC); g.pc = 0x631C; return;
            }
            0x62AC => {
                g.tick(8); g.a = 0x30;
                g.tick(8); g.write8(0xFF00, g.a);
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(16); g.push16(0x62B9); g.pc = 0x631C; return;
            }
            0x62B9 => {
                g.tick(16); g.push16(0x62BC); g.pc = 0x631C; return;
            }
            0x62BC => {
                g.tick(8); g.a = g.read8(0xFF00);
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x62C9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x62C4;
                if g.should_yield() { return; }
                continue;
            }
            0x62C4 => {
                g.tick(16); g.push16(0x62C7); g.pc = 0x62CE; return;
            }
            0x62C7 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x62C9 => {
                g.tick(16); g.push16(0x62CC); g.pc = 0x62CE; return;
            }
            0x62CC => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x62CE => {
                g.tick(12); g.set_hl(0x6841);
                g.tick(16); g.push16(0x62D4); g.pc = 0x61B4; return;
            }
            0x62D4 => {
                g.tick(16);
                g.pc = 0x631C;
                if g.should_yield() { return; }
                continue;
            }
            0x62D7 => {
                g.tick(4); g.ime = false; g.ime_delay = 0;
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x62DC); g.pc = 0x0061; return;
            }
            0x62DC => {
                g.tick(8); g.a = 0xE4;
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x62E3); g.pc = 0x6520; return;
            }
            0x62E3 => {
                g.tick(12); g.set_de(0x8800);
                g.tick(12); g.a = g.read8(0xCF2C);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x62F1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x62EC;
                if g.should_yield() { return; }
                continue;
            }
            0x62EC => {
                g.tick(16); g.push16(0x62EF); g.pc = 0x65FB; return;
            }
            0x62EF => {
                g.tick(12);
                g.pc = 0x62F7;
                if g.should_yield() { return; }
                continue;
            }
            0x62F1 => {
                g.tick(12); g.set_bc(0x1000);
                g.tick(16); g.push16(0x62F7); g.pc = 0x00B1; return;
            }
            0x62F7 => {
                g.tick(12); g.set_hl(0x9800);
                g.tick(12); g.set_de(0x000C);
                g.tick(8); g.a = 0x80;
                g.tick(8); g.c = 0x0D;
                g.pc = 0x6301;
                if g.should_yield() { return; }
            }
            0x6301 => {
                g.tick(8); g.b = 0x14;
                g.pc = 0x6303;
                if g.should_yield() { return; }
            }
            0x6303 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6303;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6308;
                if g.should_yield() { return; }
                continue;
            }
            0x6308 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6301;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x630C;
                if g.should_yield() { return; }
                continue;
            }
            0x630C => {
                g.tick(8); g.a = 0xE3;
                g.tick(8); g.write8(0xFF40, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x6314); g.pc = 0x61B4; return;
            }
            0x6314 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x631A); g.pc = 0x6520; return;
            }
            0x631A => {
                g.tick(4); if !g.ime { g.ime_delay = 1; }
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x631C => {
                g.tick(12); g.set_de(0x1B58);
                g.pc = 0x631F;
                if g.should_yield() { return; }
            }
            0x631F => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x631F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6327;
                if g.should_yield() { return; }
                continue;
            }
            0x6327 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6328 => {
                g.tick(8); g.a = g.read8(0xFFFE);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x633E;
                    return;
                }
                g.tick(8);
                g.pc = 0x632D;
                if g.should_yield() { return; }
                continue;
            }
            0x632D => {
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x6331); g.pc = 0x6346; return;
            }
            0x6331 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x6335); g.pc = 0x6346; return;
            }
            0x6335 => {
                g.tick(8); g.a = g.read8(0xFF40);
                g.tick(8); g.alu_and(0x80);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x633A;
                if g.should_yield() { return; }
                continue;
            }
            0x633A => {
                g.tick(16); g.push16(0x633D); g.pc = 0x3DDB; return;
            }
            0x633D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_633e(g: &mut Gb) {
    loop {
        match g.pc {
            0x633E => {
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x6342); g.pc = 0x61B4; return;
            }
            0x6342 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16);
                g.pc = 0x61B4;
                return;
            }
            0x6346 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0xF8);
                g.tick(8); g.alu_cp(0x20);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x65BE;
                    return;
                }
                g.tick(12);
                g.pc = 0x634E;
                if g.should_yield() { return; }
                continue;
            }
            0x634E => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x6355); g.pc = 0x63FE; return;
            }
            0x6355 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12); g.write8(0xDEE1, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xDEE2, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x6361); g.pc = 0x640F; return;
            }
            0x6361 => {
                g.tick(8); g.a = 0x00;
                g.tick(16); g.push16(0x6366); g.pc = 0x6470; return;
            }
            0x6366 => {
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x636B); g.pc = 0x640F; return;
            }
            0x636B => {
                g.tick(8); g.a = 0x00;
                g.tick(16); g.push16(0x6370); g.pc = 0x64DF; return;
            }
            0x6370 => {
                g.tick(8); g.a = 0x02;
                g.tick(16); g.push16(0x6375); g.pc = 0x640F; return;
            }
            0x6375 => {
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x637A); g.pc = 0x64DF; return;
            }
            0x637A => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x6381); g.pc = 0x63FE; return;
            }
            0x6381 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12); g.write8(0xDEE3, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xDEE4, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x638D); g.pc = 0x640F; return;
            }
            0x638D => {
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x6392); g.pc = 0x6470; return;
            }
            0x6392 => {
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x6397); g.pc = 0x640F; return;
            }
            0x6397 => {
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x639C); g.pc = 0x64DF; return;
            }
            0x639C => {
                g.tick(8); g.a = 0x02;
                g.tick(16); g.push16(0x63A1); g.pc = 0x640F; return;
            }
            0x63A1 => {
                g.tick(8); g.a = 0x05;
                g.tick(16); g.push16(0x63A6); g.pc = 0x64DF; return;
            }
            0x63A6 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x63AD); g.pc = 0x63FE; return;
            }
            0x63AD => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12); g.write8(0xDEE5, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xDEE6, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x63B9); g.pc = 0x640F; return;
            }
            0x63B9 => {
                g.tick(8); g.a = 0x02;
                g.tick(16); g.push16(0x63BE); g.pc = 0x6470; return;
            }
            0x63BE => {
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x63C3); g.pc = 0x640F; return;
            }
            0x63C3 => {
                g.tick(8); g.a = 0x02;
                g.tick(16); g.push16(0x63C8); g.pc = 0x64DF; return;
            }
            0x63C8 => {
                g.tick(8); g.a = 0x02;
                g.tick(16); g.push16(0x63CD); g.pc = 0x640F; return;
            }
            0x63CD => {
                g.tick(8); g.a = 0x06;
                g.tick(16); g.push16(0x63D2); g.pc = 0x64DF; return;
            }
            0x63D2 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(16); g.push16(0x63D8); g.pc = 0x63FE; return;
            }
            0x63D8 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12); g.write8(0xDEE7, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xDEE8, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x63E4); g.pc = 0x640F; return;
            }
            0x63E4 => {
                g.tick(8); g.a = 0x03;
                g.tick(16); g.push16(0x63E9); g.pc = 0x6470; return;
            }
            0x63E9 => {
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x63EE); g.pc = 0x640F; return;
            }
            0x63EE => {
                g.tick(8); g.a = 0x03;
                g.tick(16); g.push16(0x63F3); g.pc = 0x64DF; return;
            }
            0x63F3 => {
                g.tick(8); g.a = 0x02;
                g.tick(16); g.push16(0x63F8); g.pc = 0x640F; return;
            }
            0x63F8 => {
                g.tick(8); g.a = 0x07;
                g.tick(16); g.push16(0x63FD); g.pc = 0x64DF; return;
            }
            0x63FD => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x63FE => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(12); g.set_de(0x6AF9);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x640F => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6419;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6412;
                if g.should_yield() { return; }
                continue;
            }
            0x6412 => {
                g.tick(8); g.a = g.read8(0xFF47);
                g.tick(12); g.write8(0xDEF1, g.a);
                g.tick(12);
                g.pc = 0x6428;
                return;
            }
            0x6419 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6423;
                    return;
                }
                g.tick(8);
                g.pc = 0x641C;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_641c(g: &mut Gb) {
    loop {
        match g.pc {
            0x641C => {
                g.tick(8); g.a = g.read8(0xFF48);
                g.tick(12); g.write8(0xDEF2, g.a);
                g.tick(12);
                g.pc = 0x6428;
                if g.should_yield() { return; }
                continue;
            }
            0x6423 => {
                g.tick(8); g.a = g.read8(0xFF49);
                g.tick(12); g.write8(0xDEF3, g.a);
                g.pc = 0x6428;
                if g.should_yield() { return; }
            }
            0x6428 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_and(0x03);
                g.tick(16); g.push16(0x642E); g.pc = 0x646A; return;
            }
            0x642E => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xDEE9, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xDEEA, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rrca();
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_and(0x03);
                g.tick(16); g.push16(0x643F); g.pc = 0x646A; return;
            }
            0x643F => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xDEEB, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xDEEC, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rrca();
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_and(0x03);
                g.tick(16); g.push16(0x6450); g.pc = 0x646A; return;
            }
            0x6450 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xDEED, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xDEEE, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rrca();
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_and(0x03);
                g.tick(16); g.push16(0x6461); g.pc = 0x646A; return;
            }
            0x6461 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xDEEF, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xDEF0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x646A => {
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6470 => {
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.alu_or(0x80);
                g.tick(8); g.write8(0xFF68, g.a);
                g.tick(12); g.set_de(0xFF69);
                g.tick(12); g.set_hl(0xDEE9);
                g.tick(8); g.b = 0x02;
                g.tick(8); g.a = g.read8(0xFF40);
                g.tick(8); g.alu_and(0x80);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6494;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6486;
                if g.should_yield() { return; }
                continue;
            }
            0x6486 => {
                g.tick(16); g.push16(0x6489); g.pc = 0x651B; return;
            }
            0x6489 => {
                g.tick(16); g.push16(0x648C); g.pc = 0x651B; return;
            }
            0x648C => {
                g.tick(16); g.push16(0x648F); g.pc = 0x651B; return;
            }
            0x648F => {
                g.tick(16); g.push16(0x6492); g.pc = 0x651B; return;
            }
            0x6492 => {
                g.tick(12);
                g.pc = 0x64A0;
                if g.should_yield() { return; }
                continue;
            }
            0x6494 => {
                g.tick(16); g.push16(0x6497); g.pc = 0x6511; return;
            }
            0x6497 => {
                g.tick(16); g.push16(0x649A); g.pc = 0x6511; return;
            }
            0x649A => {
                g.tick(16); g.push16(0x649D); g.pc = 0x6511; return;
            }
            0x649D => {
                g.tick(16); g.push16(0x64A0); g.pc = 0x6511; return;
            }
            0x64A0 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x64A2 => {
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.set_de(0xDEF5);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12); g.set_de(0xDEE9);
                g.tick(8); g.c = 0x08;
                g.pc = 0x64B2;
                if g.should_yield() { return; }
            }
            0x64B2 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x64B2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x64B8;
                if g.should_yield() { return; }
                continue;
            }
            0x64B8 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x64BA => {
                g.tick(8); g.a = g.read8(0xFF40);
                g.tick(8); g.alu_and(0x80);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x64C7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x64C0;
                if g.should_yield() { return; }
                continue;
            }
            0x64C0 => {
                g.tick(4); g.ime = false; g.ime_delay = 0;
                g.pc = 0x64C1;
                if g.should_yield() { return; }
            }
            0x64C1 => {
                g.tick(8); g.a = g.read8(0xFF44);
                g.tick(8); g.alu_cp(0x90);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x64C1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x64C7;
                if g.should_yield() { return; }
                continue;
            }
            0x64C7 => {
                g.tick(16); g.push16(0x64CA); g.pc = 0x64CC; return;
            }
            0x64CA => {
                g.tick(4); if !g.ime { g.ime_delay = 1; }
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x64CC => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.alu_or(0x80);
                g.tick(8); g.write8(0xFF68, g.a);
                g.tick(12); g.set_de(0xFF69);
                g.tick(12); g.set_hl(0xDEF5);
                g.tick(8); g.c = 0x20;
                g.pc = 0x64D9;
                if g.should_yield() { return; }
            }
            0x64D9 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x64D9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x64DE;
                if g.should_yield() { return; }
                continue;
            }
            0x64DE => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x64DF => {
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.alu_or(0x80);
                g.tick(8); g.write8(0xFF6A, g.a);
                g.tick(12); g.set_de(0xFF6B);
                g.tick(12); g.set_hl(0xDEE9);
                g.tick(8); g.b = 0x02;
                g.tick(8); g.a = g.read8(0xFF40);
                g.tick(8); g.alu_and(0x80);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6503;
                    return;
                }
                g.tick(8);
                g.pc = 0x64F5;
                if g.should_yield() { return; }
                continue;
            }
            0x64F5 => {
                g.tick(16); g.push16(0x64F8); g.pc = 0x651B; return;
            }
            0x64F8 => {
                g.tick(16); g.push16(0x64FB); g.pc = 0x651B; return;
            }
            0x64FB => {
                g.tick(16); g.push16(0x64FE); g.pc = 0x651B; return;
            }
            0x64FE => {
                g.tick(16); g.push16(0x6501); g.pc = 0x651B; return;
            }
            0x6501 => {
                g.tick(12);
                g.pc = 0x650F;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_6503(g: &mut Gb) {
    loop {
        match g.pc {
            0x6503 => {
                g.tick(16); g.push16(0x6506); g.pc = 0x6511; return;
            }
            0x6506 => {
                g.tick(16); g.push16(0x6509); g.pc = 0x6511; return;
            }
            0x6509 => {
                g.tick(16); g.push16(0x650C); g.pc = 0x6511; return;
            }
            0x650C => {
                g.tick(16); g.push16(0x650F); g.pc = 0x6511; return;
            }
            0x650F => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6511 => {
                g.tick(8); g.a = g.read8(0xFF41);
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6511;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6516;
                if g.should_yield() { return; }
                continue;
            }
            0x6516 => {
                g.tick(8); g.a = g.read8(0xFF41);
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6516;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x651B;
                if g.should_yield() { return; }
                continue;
            }
            0x651B => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6520 => {
                g.tick(8); g.a = g.read8(0xFFFE);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6524;
                if g.should_yield() { return; }
                continue;
            }
            0x6524 => {
                g.tick(12); g.a = g.read8(0xDEE1);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xDEE2);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x6530); g.pc = 0x640F; return;
            }
            0x6530 => {
                g.tick(8); g.a = 0x00;
                g.tick(16); g.push16(0x6535); g.pc = 0x64A2; return;
            }
            0x6535 => {
                g.tick(12); g.a = g.read8(0xDEE3);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xDEE4);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x6541); g.pc = 0x640F; return;
            }
            0x6541 => {
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x6546); g.pc = 0x64A2; return;
            }
            0x6546 => {
                g.tick(12); g.a = g.read8(0xDEE5);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xDEE6);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x6552); g.pc = 0x640F; return;
            }
            0x6552 => {
                g.tick(8); g.a = 0x02;
                g.tick(16); g.push16(0x6557); g.pc = 0x64A2; return;
            }
            0x6557 => {
                g.tick(12); g.a = g.read8(0xDEE7);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xDEE8);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x6563); g.pc = 0x640F; return;
            }
            0x6563 => {
                g.tick(8); g.a = 0x03;
                g.tick(16); g.push16(0x6568); g.pc = 0x64A2; return;
            }
            0x6568 => {
                g.tick(16); g.push16(0x656B); g.pc = 0x64BA; return;
            }
            0x656B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x656C => {
                g.tick(12); g.a = g.read8(0xDEE1);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xDEE2);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(16); g.push16(0x6578); g.pc = 0x640F; return;
            }
            0x6578 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(16); g.push16(0x657F); g.pc = 0x64DF; return;
            }
            0x657F => {
                g.tick(12); g.a = g.read8(0xDEE3);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xDEE4);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(16); g.push16(0x658B); g.pc = 0x640F; return;
            }
            0x658B => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(16); g.push16(0x6593); g.pc = 0x64DF; return;
            }
            0x6593 => {
                g.tick(12); g.a = g.read8(0xDEE5);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xDEE6);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(16); g.push16(0x659F); g.pc = 0x640F; return;
            }
            0x659F => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(8); g.alu_add(0x02);
                g.tick(16); g.push16(0x65A8); g.pc = 0x64DF; return;
            }
            0x65A8 => {
                g.tick(12); g.a = g.read8(0xDEE7);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xDEE8);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(16); g.push16(0x65B4); g.pc = 0x640F; return;
            }
            0x65B4 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(8); g.alu_add(0x03);
                g.tick(16); g.push16(0x65BD); g.pc = 0x64DF; return;
            }
            0x65BD => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x65BE => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.set_hl(0x65E2);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x65C5;
                if g.should_yield() { return; }
            }
            0x65C5 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.pc = 0x65C6;
                if g.should_yield() { return; }
            }
            0x65C6 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65CF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65C9;
                if g.should_yield() { return; }
                continue;
            }
            0x65C9 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65C6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65CE;
                if g.should_yield() { return; }
                continue;
            }
            0x65CE => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x65CF => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65D9;
                    return;
                }
                g.tick(8);
                g.pc = 0x65D4;
                if g.should_yield() { return; }
                continue;
            }
            0x65D4 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65C5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65D8;
                if g.should_yield() { return; }
                continue;
            }
            0x65D8 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_65d9(g: &mut Gb) {
    loop {
        match g.pc {
            0x65D9 => {
                g.tick(8); g.b = 0x2F;
                g.tick(12); g.set_hl(0x7450);
                g.tick(16); g.push16(0x65E1); g.pc = 0x3E84; return;
            }
            0x65E1 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x65FB => {
                g.tick(8); g.b = 0x80;
                g.pc = 0x65FD;
                if g.should_yield() { return; }
            }
            0x65FD => {
                g.tick(8); g.c = 0x10;
                g.pc = 0x65FF;
                if g.should_yield() { return; }
            }
            0x65FF => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65FF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6605;
                if g.should_yield() { return; }
                continue;
            }
            0x6605 => {
                g.tick(8); g.c = 0x10;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x6608;
                if g.should_yield() { return; }
            }
            0x6608 => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6608;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x660D;
                if g.should_yield() { return; }
                continue;
            }
            0x660D => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65FD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6610;
                if g.should_yield() { return; }
                continue;
            }
            0x6610 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6848 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_adc(v_t);
                g.tick(12); g.set_bc(0x0000);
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
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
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
                g.tick(4); let v_t = g.c; g.alu_and(v_t);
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
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                g.tick(12); g.set_bc(0x0000);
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
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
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
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.write8(0x0B00, (g.sp & 0xFF) as u8); g.write8(0x0B01, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x68A8;
                return;
            }
            0x6C87 => {
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(12); g.set_bc(0x1318);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(12); g.set_de(0x1058);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.sp);
                g.tick(12);
                g.pc = 0x6CA6;
                if g.should_yield() { return; }
                continue;
            }
            0x6CA6 => {
                g.tick(12);
                g.pc = 0x6CE8;
                if g.should_yield() { return; }
                continue;
            }
            0x6CE8 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12); g.set_bc(0x2018);
                g.tick(12);
                g.pc = 0x6D11;
                if g.should_yield() { return; }
                continue;
            }
            0x6D11 => {
                g.tick(12); g.sp = 0x3058;
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x6D1B;
                if g.should_yield() { return; }
                continue;
            }
            0x6D1B => {
                g.tick(12); g.set_bc(0x3018);
                g.tick(12);
                g.pc = 0x6D51;
                if g.should_yield() { return; }
                continue;
            }
            0x6D51 => {
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); g.op_rrca();
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12);
                g.pc = 0x6D71;
                if g.should_yield() { return; }
                continue;
            }
            0x6D71 => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x6D77;
                if g.should_yield() { return; }
                continue;
            }
            0x6D77 => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x6D7D;
                if g.should_yield() { return; }
                continue;
            }
            0x6D7D => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x6D83;
                if g.should_yield() { return; }
                continue;
            }
            0x6D83 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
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
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x6DB5;
                if g.should_yield() { return; }
                continue;
            }
            0x6DB5 => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x6DBB;
                if g.should_yield() { return; }
                continue;
            }
            0x6DBB => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x6DC1;
                if g.should_yield() { return; }
                continue;
            }
            0x6DC1 => {
                g.tick(12); g.set_bc(0x2B18);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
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
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x6DF5;
                if g.should_yield() { return; }
                continue;
            }
            0x6DF5 => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x6DFB;
                if g.should_yield() { return; }
                continue;
            }
            0x6DFB => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x6E01;
                if g.should_yield() { return; }
                continue;
            }
            0x6E01 => {
                g.tick(12); g.set_bc(0x2B18);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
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
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x6E35;
                if g.should_yield() { return; }
                continue;
            }
            0x6E35 => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x6E3B;
                if g.should_yield() { return; }
                continue;
            }
            0x6E3B => {
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12); g.set_bc(0x2B18);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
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
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12); g.set_bc(0x4418);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x6EC3;
                if g.should_yield() { return; }
                continue;
            }
            0x6EC3 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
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
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x6F0F;
                if g.should_yield() { return; }
                continue;
            }
            0x6F0F => {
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
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x6F35;
                if g.should_yield() { return; }
                continue;
            }
            0x6F35 => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x6F3E;
                if g.should_yield() { return; }
                continue;
            }
            0x6F3E => {
                g.tick(12);
                g.pc = 0x6F47;
                if g.should_yield() { return; }
                continue;
            }
            0x6F47 => {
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
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12); g.write8(0x0758, (g.sp & 0xFF) as u8); g.write8(0x0759, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(8); g.b = 0x58;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); g.do_stop(); g.pc = 0x6F7E; return;
            }
            0x6F7E => {
                g.tick(4); g.do_stop(); g.pc = 0x6F80; return;
            }
            0x6F80 => {
                g.tick(4); g.do_stop(); g.pc = 0x6F82; return;
            }
            0x6F82 => {
                g.tick(12);
                g.pc = 0x6FAF;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_6faf(g: &mut Gb) {
    loop {
        match g.pc {
            0x6FAF => {
                g.tick(12);
                g.pc = 0x7009;
                if g.should_yield() { return; }
                continue;
            }
            0x7009 => {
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
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7089;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7031;
                if g.should_yield() { return; }
                continue;
            }
            0x7031 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(8); g.write8(g.hl(), 0x58);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(12); g.set_bc(0x3A18);
                g.tick(12);
                g.pc = 0x7079;
                if g.should_yield() { return; }
                continue;
            }
            0x7079 => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x707F;
                if g.should_yield() { return; }
                continue;
            }
            0x707F => {
                g.tick(8); g.l = 0x18;
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(12);
                g.pc = 0x70AF;
                if g.should_yield() { return; }
                continue;
            }
            0x7089 => {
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
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x70AF;
                if g.should_yield() { return; }
            }
            0x70AF => {
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(8); g.l = 0x58;
                g.tick(12); g.set_bc(0x0158);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(12); g.set_bc(0x0158);
                g.tick(12);
                g.pc = 0x70BD;
                if g.should_yield() { return; }
                continue;
            }
            0x70BD => {
                g.tick(12); g.set_bc(0x3E18);
                g.tick(12);
                g.pc = 0x7101;
                if g.should_yield() { return; }
                continue;
            }
            0x7101 => {
                g.tick(12); g.set_bc(0x2B18);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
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
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x7135;
                if g.should_yield() { return; }
                continue;
            }
            0x7135 => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x713B;
                if g.should_yield() { return; }
                continue;
            }
            0x713B => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x7141;
                if g.should_yield() { return; }
                continue;
            }
            0x7141 => {
                g.tick(12); g.set_bc(0x2B18);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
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
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x7175;
                if g.should_yield() { return; }
                continue;
            }
            0x7175 => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x717B;
                if g.should_yield() { return; }
                continue;
            }
            0x717B => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x7181;
                if g.should_yield() { return; }
                continue;
            }
            0x7181 => {
                g.tick(12); g.set_bc(0x2B18);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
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
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x71B5;
                if g.should_yield() { return; }
                continue;
            }
            0x71B5 => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x71BB;
                if g.should_yield() { return; }
                continue;
            }
            0x71BB => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x71C1;
                if g.should_yield() { return; }
                continue;
            }
            0x71C1 => {
                g.tick(12); g.set_bc(0x2B18);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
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
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x71F5;
                if g.should_yield() { return; }
                continue;
            }
            0x71F5 => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x71FB;
                if g.should_yield() { return; }
                continue;
            }
            0x71FB => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x7201;
                if g.should_yield() { return; }
                continue;
            }
            0x7201 => {
                g.tick(12); g.set_bc(0x2A18);
                g.tick(12);
                g.pc = 0x722F;
                if g.should_yield() { return; }
                continue;
            }
            0x722F => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x7235;
                if g.should_yield() { return; }
                continue;
            }
            0x7235 => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x723B;
                if g.should_yield() { return; }
                continue;
            }
            0x723B => {
                g.tick(12); g.set_bc(0x0318);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(12); g.set_bc(0x0158);
                g.tick(12);
                g.pc = 0x7247;
                if g.should_yield() { return; }
                continue;
            }
            0x7247 => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x724D;
                if g.should_yield() { return; }
                continue;
            }
            0x724D => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(12); g.set_bc(0x0158);
                g.tick(12);
                g.pc = 0x7257;
                if g.should_yield() { return; }
                continue;
            }
            0x7257 => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x725D;
                if g.should_yield() { return; }
                continue;
            }
            0x725D => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x7264;
                if g.should_yield() { return; }
                continue;
            }
            0x7264 => {
                g.tick(12);
                g.pc = 0x7267;
                if g.should_yield() { return; }
                continue;
            }
            0x7267 => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x726D;
                if g.should_yield() { return; }
                continue;
            }
            0x726D => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x7274;
                if g.should_yield() { return; }
                continue;
            }
            0x7274 => {
                g.tick(12);
                g.pc = 0x7277;
                if g.should_yield() { return; }
                continue;
            }
            0x7277 => {
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x727D;
                if g.should_yield() { return; }
                continue;
            }
            0x727D => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(12); g.set_de(0x1058);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(12); g.set_bc(0x4118);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(12); g.set_bc(0x1318);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(12); g.set_de(0x1058);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.sp);
                g.tick(12);
                g.pc = 0x72A6;
                if g.should_yield() { return; }
                continue;
            }
            0x72A6 => {
                g.tick(12);
                g.pc = 0x72E8;
                if g.should_yield() { return; }
                continue;
            }
            0x72E8 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12); g.set_bc(0x2018);
                g.tick(12);
                g.pc = 0x7311;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_7311(g: &mut Gb) {
    loop {
        match g.pc {
            0x7311 => {
                g.tick(12); g.sp = 0x3058;
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(12); g.set_bc(0x0118);
                g.tick(12);
                g.pc = 0x731B;
                if g.should_yield() { return; }
                continue;
            }
            0x731B => {
                g.tick(12); g.set_bc(0x3018);
                g.tick(12);
                g.pc = 0x7351;
                if g.should_yield() { return; }
                continue;
            }
            0x7351 => {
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
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x743A;
                if g.should_yield() { return; }
                continue;
            }
            0x743A => {
                g.tick(12);
                g.pc = 0x747B;
                if g.should_yield() { return; }
                continue;
            }
            0x747B => {
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.op_daa();
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x7482); g.pc = 0x0038; return;
            }
            0x7482 => {
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.push16(0x7484); g.pc = 0x0038; return;
            }
            0x7484 => {
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.push16(0x7486); g.pc = 0x0038; return;
            }
            0x7486 => {
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.push16(0x7488); g.pc = 0x0038; return;
            }
            0x7488 => {
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.push16(0x748A); g.pc = 0x0038; return;
            }
            0x748A => {
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.push16(0x748C); g.pc = 0x0038; return;
            }
            0x748C => {
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.push16(0x748E); g.pc = 0x0038; return;
            }
            0x748E => {
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.push16(0x7490); g.pc = 0x0038; return;
            }
            0x7490 => {
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.push16(0x7492); g.pc = 0x0038; return;
            }
            0x7492 => {
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.push16(0x7494); g.pc = 0x0038; return;
            }
            0x7494 => {
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.push16(0x7496); g.pc = 0x0038; return;
            }
            0x7496 => {
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.push16(0x7498); g.pc = 0x0038; return;
            }
            0x7498 => {
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.pc = 0x7499;
                return;
            }
            0x765F => {
                g.tick(8); g.push16(0x7660); g.pc = 0x0020; return;
            }
            0x7660 => {
                g.tick(4);
                g.tick(8); g.push16(0x7662); g.pc = 0x0020; return;
            }
            0x7662 => {
                g.tick(4);
                g.tick(8); g.push16(0x7664); g.pc = 0x0020; return;
            }
            0x7664 => {
                g.tick(4);
                g.tick(16);
                g.pc = 0xFFC3;
                return;
            }
            0x7959 => {
                g.tick(16); g.push16(0x795C); g.pc = 0x16DD; return;
            }
            0x795C => {
                g.tick(16); g.push16(0x795F); g.pc = 0x3683; return;
            }
            0x795F => {
                g.tick(16); g.push16(0x7962); g.pc = 0x36A3; return;
            }
            0x7962 => {
                g.tick(16); g.push16(0x7965); g.pc = 0x7994; return;
            }
            0x7965 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7975;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7967;
                if g.should_yield() { return; }
                continue;
            }
            0x7967 => {
                g.tick(16); g.push16(0x796A); g.pc = 0x79FC; return;
            }
            0x796A => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7975;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x796C;
                if g.should_yield() { return; }
                continue;
            }
            0x796C => {
                g.tick(16); g.push16(0x796F); g.pc = 0x7A24; return;
            }
            0x796F => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7975;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7971;
                if g.should_yield() { return; }
                continue;
            }
            0x7971 => {
                g.tick(8); g.a = 0x02;
                g.tick(12);
                g.pc = 0x798B;
                if g.should_yield() { return; }
                continue;
            }
            0x7975 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8); g.push16(g.hl());
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x798F);
                g.tick(16); g.push16(0x7981); g.pc = 0x3C36; return;
            }
            0x7981 => {
                g.tick(8); g.c = 0x64;
                g.tick(16); g.push16(0x7986); g.pc = 0x372F; return;
            }
            0x7986 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.pc = 0x798B;
                if g.should_yield() { return; }
            }
            0x798B => {
                g.tick(12); g.write8(0xD087, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7994 => {
                g.tick(16); g.push16(0x7997); g.pc = 0x7E9F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

