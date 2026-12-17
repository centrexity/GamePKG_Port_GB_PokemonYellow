// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x00 (part 8).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_00_3c2c(g: &mut Gb) {
    loop {
        match g.pc {
            0x3C2C => {
                g.tick(8); g.a = 0x01;
                g.pc = 0x3C2E;
                if g.should_yield() { return; }
            }
            0x3C2E => {
                g.tick(12); g.write8(0xCF0C, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3C36 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x3C3F); g.pc = 0x3010; return;
            }
            0x3C3F => {
                g.tick(16); g.push16(0x3C42); g.pc = 0x231C; return;
            }
            0x3C42 => {
                g.tick(16); g.push16(0x3C45); g.pc = 0x3DDB; return;
            }
            0x3C45 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x3C46;
                if g.should_yield() { return; }
            }
            0x3C46 => {
                g.tick(12); g.set_bc(0xC4B9);
                g.tick(16);
                g.pc = 0x1919;
                return;
            }
            0x3C5B => {
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF95, g.a);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3C84;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3C6A;
                if g.should_yield() { return; }
                continue;
            }
            0x3C6A => {
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3C7B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3C6E;
                if g.should_yield() { return; }
                continue;
            }
            0x3C6E => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(12);
                g.pc = 0x3C87;
                if g.should_yield() { return; }
                continue;
            }
            0x3C7B => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(12);
                g.pc = 0x3C87;
                if g.should_yield() { return; }
                continue;
            }
            0x3C84 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.write8(0xFF98, g.a);
                g.pc = 0x3C87;
                if g.should_yield() { return; }
            }
            0x3C87 => {
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3CF8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3C92;
                if g.should_yield() { return; }
                continue;
            }
            0x3C92 => {
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3CE8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3C96;
                if g.should_yield() { return; }
                continue;
            }
            0x3C96 => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3CD7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3C9A;
                if g.should_yield() { return; }
                continue;
            }
            0x3C9A => {
                g.tick(8); g.alu_cp(0x05);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3CC6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3C9E;
                if g.should_yield() { return; }
                continue;
            }
            0x3C9E => {
                g.tick(8); g.alu_cp(0x06);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3CB4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3CA2;
                if g.should_yield() { return; }
                continue;
            }
            0x3CA2 => {
                g.tick(8); g.a = 0x0F;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.a = 0x42;
                g.tick(8); g.write8(0xFF9A, g.a);
                g.tick(8); g.a = 0x40;
                g.tick(8); g.write8(0xFF9B, g.a);
                g.tick(16); g.push16(0x3CB1); g.pc = 0x3D21; return;
            }
            0x3CB1 => {
                g.tick(16); g.push16(0x3CB4); g.pc = 0x3D85; return;
            }
            0x3CB4 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.a = 0x86;
                g.tick(8); g.write8(0xFF9A, g.a);
                g.tick(8); g.a = 0xA0;
                g.tick(8); g.write8(0xFF9B, g.a);
                g.tick(16); g.push16(0x3CC3); g.pc = 0x3D21; return;
            }
            0x3CC3 => {
                g.tick(16); g.push16(0x3CC6); g.pc = 0x3D85; return;
            }
            0x3CC6 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.a = 0x27;
                g.tick(8); g.write8(0xFF9A, g.a);
                g.tick(8); g.a = 0x10;
                g.tick(8); g.write8(0xFF9B, g.a);
                g.tick(16); g.push16(0x3CD4); g.pc = 0x3D21; return;
            }
            0x3CD4 => {
                g.tick(16); g.push16(0x3CD7); g.pc = 0x3D85; return;
            }
            0x3CD7 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFF9A, g.a);
                g.tick(8); g.a = 0xE8;
                g.tick(8); g.write8(0xFF9B, g.a);
                g.tick(16); g.push16(0x3CE5); g.pc = 0x3D21; return;
            }
            0x3CE5 => {
                g.tick(16); g.push16(0x3CE8); g.pc = 0x3D85; return;
            }
            0x3CE8 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF9A, g.a);
                g.tick(8); g.a = 0x64;
                g.tick(8); g.write8(0xFF9B, g.a);
                g.tick(16); g.push16(0x3CF5); g.pc = 0x3D21; return;
            }
            0x3CF5 => {
                g.tick(16); g.push16(0x3CF8); g.pc = 0x3D85; return;
            }
            0x3CF8 => {
                g.tick(8); g.c = 0x00;
                g.tick(8); g.a = g.read8(0xFF98);
                g.pc = 0x3CFC;
                if g.should_yield() { return; }
            }
            0x3CFC => {
                g.tick(8); g.alu_cp(0x0A);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3D05;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3D00;
                if g.should_yield() { return; }
                continue;
            }
            0x3D00 => {
                g.tick(8); g.alu_sub(0x0A);
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(12);
                g.pc = 0x3CFC;
                if g.should_yield() { return; }
                continue;
            }
            0x3D05 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF95);
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(8); g.write8(0xFF95, g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3D12;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3D0D;
                if g.should_yield() { return; }
                continue;
            }
            0x3D0D => {
                g.tick(16); g.push16(0x3D10); g.pc = 0x3D7F; return;
            }
            0x3D10 => {
                g.tick(12);
                g.pc = 0x3D16;
                if g.should_yield() { return; }
                continue;
            }
            0x3D11 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.pc = 0x3D12;
                if g.should_yield() { return; }
            }
            0x3D12 => {
                g.tick(8); g.a = 0xF6;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x3D16;
                if g.should_yield() { return; }
            }
            0x3D16 => {
                g.tick(16); g.push16(0x3D19); g.pc = 0x3D85; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_3d19(g: &mut Gb) {
    loop {
        match g.pc {
            0x3D19 => {
                g.tick(8); g.a = 0xF6;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3D21 => {
                g.tick(8); g.c = 0x00;
                g.pc = 0x3D23;
                if g.should_yield() { return; }
            }
            0x3D23 => {
                g.tick(8); g.a = g.read8(0xFF99);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(8); g.write8(0xFF9C, g.a);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3D73;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3D2D;
                if g.should_yield() { return; }
                continue;
            }
            0x3D2D => {
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.a = g.read8(0xFF9A);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(8); g.write8(0xFF9D, g.a);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3D45;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3D3A;
                if g.should_yield() { return; }
                continue;
            }
            0x3D3A => {
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(8); g.alu_or(0x00);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3D6F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3D40;
                if g.should_yield() { return; }
                continue;
            }
            0x3D3B => {
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(8); g.alu_or(0x00);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3D6F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3D40;
                if g.should_yield() { return; }
                continue;
            }
            0x3D40 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.a = g.read8(0xFF97);
                g.pc = 0x3D45;
                if g.should_yield() { return; }
            }
            0x3D45 => {
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(8); g.a = g.read8(0xFF9B);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(8); g.write8(0xFF9E, g.a);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3D65;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3D52;
                if g.should_yield() { return; }
                continue;
            }
            0x3D52 => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3D60;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3D57;
                if g.should_yield() { return; }
                continue;
            }
            0x3D57 => {
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3D6B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3D5C;
                if g.should_yield() { return; }
                continue;
            }
            0x3D5C => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x3D60;
                if g.should_yield() { return; }
            }
            0x3D60 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(8); g.a = g.read8(0xFF98);
                g.pc = 0x3D65;
                if g.should_yield() { return; }
            }
            0x3D65 => {
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(12);
                g.pc = 0x3D23;
                if g.should_yield() { return; }
                continue;
            }
            0x3D6B => {
                g.tick(8); g.a = g.read8(0xFF9D);
                g.tick(8); g.write8(0xFF97, g.a);
                g.pc = 0x3D6F;
                if g.should_yield() { return; }
            }
            0x3D6F => {
                g.tick(8); g.a = g.read8(0xFF9C);
                g.tick(8); g.write8(0xFF96, g.a);
                g.pc = 0x3D73;
                if g.should_yield() { return; }
            }
            0x3D73 => {
                g.tick(8); g.a = g.read8(0xFF95);
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3D7F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3D78;
                if g.should_yield() { return; }
                continue;
            }
            0x3D78 => {
                g.tick(8); g.a = 0xF6;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.write8(0xFF95, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3D7F => {
                g.tick(8);
                let v_t = g.d; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x3D82;
                if g.should_yield() { return; }
                continue;
            }
            0x3D82 => {
                g.tick(8); g.write8(g.hl(), 0xF6);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3D85 => {
                g.tick(8);
                let v_t = g.d; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3D91;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3D89;
                if g.should_yield() { return; }
                continue;
            }
            0x3D89 => {
                g.tick(8);
                let v_t = g.d; g.cb_bit(6, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3D91;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3D8D;
                if g.should_yield() { return; }
                continue;
            }
            0x3D8D => {
                g.tick(8); g.a = g.read8(0xFF95);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x3D91;
                if g.should_yield() { return; }
                continue;
            }
            0x3D91 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x3D92;
                if g.should_yield() { return; }
            }
            0x3D92 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3D93 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.set_de(0x3DA3);
                g.tick(8); g.push16(g.de());
                g.tick(4); g.pc = g.hl(); return;
            }
            0x3DA3 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3DA7 => {
                g.tick(8); g.b = 0x00;
                g.pc = 0x3DA9;
                if g.should_yield() { return; }
            }
            0x3DA9 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x3DAA;
                if g.should_yield() { return; }
            }
            0x3DAA => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3DB6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3DAF;
                if g.should_yield() { return; }
                continue;
            }
            0x3DAF => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3DB8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3DB2;
                if g.should_yield() { return; }
                continue;
            }
            0x3DB2 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12);
                g.pc = 0x3DAA;
                if g.should_yield() { return; }
                continue;
            }
            0x3DB6 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3DB8 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3DBA => {
                g.tick(12); g.set_hl(0x401B);
                g.tick(8); g.b = 0x05;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x3DC2 => {
                g.tick(16); g.push16(0x3DC5); g.pc = 0x0082; return;
            }
            0x3DC5 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16); g.push16(0x3DCD); g.pc = 0x3E1E; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_3dcc(g: &mut Gb) {
    loop {
        match g.pc {
            0x3DCC => {
                g.tick(8); g.a = 0xCD;
                g.tick(12); let v_w = g.alu_add_sp(0x36); g.set_hl(v_w);
                g.pc = 0x3DD0;
                if g.should_yield() { return; }
            }
            0x3DCD => {
                g.tick(16); g.push16(0x3DD0); g.pc = 0x36F8; return;
            }
            0x3DD0 => {
                g.tick(16); g.push16(0x3DD3); g.pc = 0x36A3; return;
            }
            0x3DD3 => {
                g.tick(16); g.push16(0x3DD6); g.pc = 0x3E03; return;
            }
            0x3DD6 => {
                g.tick(12);
                g.pc = 0x3DDB;
                if g.should_yield() { return; }
                continue;
            }
            0x3DD8 => {
                g.tick(16); g.push16(0x3DDB); g.pc = 0x3DF2; return;
            }
            0x3DDB => {
                g.tick(8); g.c = 0x03;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x3DE0 => {
                g.tick(8); g.a = 0xE4;
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(8); g.a = 0xD0;
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(16); g.push16(0x3DEB); g.pc = 0x3021; return;
            }
            0x3DEB => {
                g.tick(16); g.push16(0x3DEE); g.pc = 0x3040; return;
            }
            0x3DEE => {
                g.tick(16); g.push16(0x3DF1); g.pc = 0x3061; return;
            }
            0x3DF1 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3DF2 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x3DFC); g.pc = 0x3021; return;
            }
            0x3DFC => {
                g.tick(16); g.push16(0x3DFF); g.pc = 0x3040; return;
            }
            0x3DFF => {
                g.tick(16); g.push16(0x3E02); g.pc = 0x3061; return;
            }
            0x3E00 => {
                g.tick(4); let v_t = g.c; g.h = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3DCC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3E03;
                if g.should_yield() { return; }
                continue;
            }
            0x3E02 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3E03 => {
                g.tick(8); g.b = 0xFF;
                g.pc = 0x3E05;
                if g.should_yield() { return; }
            }
            0x3E05 => {
                g.tick(12); g.a = g.read8(0xCF1A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x3E0A;
                if g.should_yield() { return; }
                continue;
            }
            0x3E0A => {
                g.tick(8); g.a = 0x45;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x3E0F => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.alu_cp(0x1B);
                g.tick(8); g.d = 0x00;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3E1C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3E16;
                if g.should_yield() { return; }
                continue;
            }
            0x3E13 => {
                g.tick(4);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3E1C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3E16;
                if g.should_yield() { return; }
                continue;
            }
            0x3E16 => {
                g.tick(8); g.alu_cp(0x0A);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3E1C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3E1B;
                if g.should_yield() { return; }
                continue;
            }
            0x3E1B => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x3E1C;
                if g.should_yield() { return; }
            }
            0x3E1C => {
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3E1E => {
                g.tick(12); g.set_hl(0xCFC3);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD3A7, g.a);
                g.tick(16); g.push16(0x3E2D); g.pc = 0x0061; return;
            }
            0x3E2D => {
                g.tick(16); g.push16(0x3E30); g.pc = 0x3DBA; return;
            }
            0x3E30 => {
                g.tick(16); g.push16(0x3E33); g.pc = 0x007B; return;
            }
            0x3E33 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x3E39); g.pc = 0x07D7; return;
            }
            0x3E39 => {
                g.tick(16); g.push16(0x3E3C); g.pc = 0x3683; return;
            }
            0x3E3C => {
                g.tick(16);
                g.pc = 0x231C;
                return;
            }
            0x3E3F => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xCF95, g.a);
                g.tick(12); g.set_hl(0xD31C);
                g.tick(16); g.push16(0x3E50); g.pc = 0x2ACD; return;
            }
            0x3E50 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x3E51;
                if g.should_yield() { return; }
                continue;
            }
            0x3E51 => {
                g.tick(16); g.push16(0x3E54); g.pc = 0x2EC4; return;
            }
            0x3E54 => {
                g.tick(16); g.push16(0x3E57); g.pc = 0x3813; return;
            }
            0x3E57 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3E59 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(8); g.b = 0x3D;
                g.tick(12); g.set_hl(0x66FA);
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_3e6d(g: &mut Gb) {
    loop {
        match g.pc {
            0x3E6D => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.b = 0x3D;
                g.tick(12); g.set_hl(0x67DC);
                g.tick(16); g.push16(0x3E78); g.pc = 0x3E84; return;
            }
            0x3E78 => {
                g.tick(8); g.a = g.read8(0xFFD3);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3E7E => {
                g.tick(8); g.write8(0xFFB8, g.a);
                g.tick(12); g.write8(0x2000, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3E84 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.write8(0xFFB8, g.a);
                g.tick(12); g.write8(0x2000, g.a);
                g.tick(16); g.push16(0x3E90); g.pc = 0x3E98; return;
            }
            0x3E90 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.write8(0xFFB8, g.a);
                g.tick(12); g.write8(0x2000, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3E98 => {
                g.tick(4); g.pc = g.hl(); return;
            }
            0x3E99 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0x6000, g.a);
                g.tick(8); g.a = 0x0A;
                g.tick(12); g.write8(0x0000, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0x4000, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3EA9 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0x6000, g.a);
                g.tick(12); g.write8(0x0000, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3EB4 => {
                g.tick(12); g.write8(0xCC4E, g.a);
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(12); g.write8(0xCF12, g.a);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x3D;
                g.tick(8); g.write8(0xFFB8, g.a);
                g.tick(12); g.write8(0x2000, g.a);
                g.tick(16); g.push16(0x3EC7); g.pc = 0x67ED; return;
            }
            0x3EC7 => {
                g.tick(12); g.a = g.read8(0xD0B6);
                g.tick(16); g.push16(0x3ECD); g.pc = 0x3E7E; return;
            }
            0x3ECD => {
                g.tick(12); g.set_de(0x3ED2);
                g.tick(8); g.push16(g.de());
                g.pc = 0x3ED1;
                if g.should_yield() { return; }
            }
            0x3ED1 => {
                g.tick(4); g.pc = g.hl(); return;
            }
            0x3ED2 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x3ED6); g.pc = 0x3E7E; return;
            }
            0x3ED6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3ED7 => {
                g.tick(12); g.a = g.read8(0xCC4F);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.a = g.read8(0xCC50);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xCC51);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xCC52);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xCC53);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC54);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3EF0 => {
                g.tick(8); g.b = 0x07;
                g.tick(12); g.set_hl(0x64BF);
                g.tick(16); g.push16(0x3EF8); g.pc = 0x3E84; return;
            }
            0x3EF8 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3EF9 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3F31;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3F02;
                if g.should_yield() { return; }
                continue;
            }
            0x3F02 => {
                g.tick(8); g.a = 0x3C;
                g.tick(16); g.push16(0x3F07); g.pc = 0x3E7E; return;
            }
            0x3F07 => {
                g.tick(16); g.push16(0x3F0A); g.pc = 0x65F8; return;
            }
            0x3F0A => {
                g.tick(8); g.a = g.read8(0xFFEE);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3F1F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3F0F;
                if g.should_yield() { return; }
                continue;
            }
            0x3F0F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFEB, g.a);
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(16); g.push16(0x3F18); g.pc = 0x3E7E; return;
            }
            0x3F18 => {
                g.tick(16); g.push16(0x3F1B); g.pc = 0x3E98; return;
            }
            0x3F1B => {
                g.tick(8); g.a = g.read8(0xFFEB);
                g.tick(12);
                g.pc = 0x3F33;
                if g.should_yield() { return; }
                continue;
            }
            0x3F1F => {
                g.tick(8); g.a = 0x35;
                g.tick(16); g.push16(0x3F24); g.pc = 0x3EB4; return;
            }
            0x3F24 => {
                g.tick(8); g.b = 0x03;
                g.tick(12); g.set_hl(0x79DE);
                g.tick(16); g.push16(0x3F2C); g.pc = 0x3E84; return;
            }
            0x3F2C => {
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3F33;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3F31;
                if g.should_yield() { return; }
                continue;
            }
            0x3F31 => {
                g.tick(8); g.a = 0xFF;
                g.pc = 0x3F33;
                if g.should_yield() { return; }
            }
            0x3F33 => {
                g.tick(8); g.write8(0xFFEB, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x3F39); g.pc = 0x3E7E; return;
            }
            0x3F39 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3F3A => {
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(12); g.set_hl(0x3F67);
                g.tick(16); g.push16(0x3F42); g.pc = 0x3F54; return;
            }
            0x3F42 => {
                g.tick(12); g.set_hl(0xCF11);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x3F4A); g.pc = 0x2817; return;
            }
            0x3F4A => {
                g.tick(12); g.set_hl(0xD36B);
                g.tick(8); g.a = g.read8(0xFFEC);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFFED);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3F54 => {
                g.tick(12); g.a = g.read8(0xD36B);
                g.tick(8); g.write8(0xFFEC, g.a);
                g.tick(12); g.a = g.read8(0xD36C);
                g.tick(8); g.write8(0xFFED, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD36B, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD36C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3F70 => {
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(8); g.push16(0x3F78); g.pc = 0x0030; return;
            }
            0x3F78 => {
                g.tick(4);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_t = g.h; g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.h; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.sp);
                g.tick(4); let v_t = g.h; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); g.pc = g.hl(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

