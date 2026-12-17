// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x11 (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_11_410b(g: &mut Gb) {
    loop {
        match g.pc {
            0x410B => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x4121 => {
                g.tick(12); g.set_hl(0x413C);
                g.tick(16); g.push16(0x4127); g.pc = 0x3C36; return;
            }
            0x4127 => {
                g.tick(16); g.push16(0x412A); g.pc = 0x35EF; return;
            }
            0x412A => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0x4146);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4136;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4133;
                if g.should_yield() { return; }
                continue;
            }
            0x4133 => {
                g.tick(12); g.set_hl(0x4141);
                g.pc = 0x4136;
                if g.should_yield() { return; }
            }
            0x4136 => {
                g.tick(16); g.push16(0x4139); g.pc = 0x3C36; return;
            }
            0x4139 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4169 => {
                g.tick(12); g.set_hl(0xD309);
                g.tick(8); g.b = 0x13;
                g.tick(16); g.push16(0x4171); g.pc = 0x2A81; return;
            }
            0x4171 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(12); g.set_hl(0xD2F6);
                g.tick(8); g.b = 0x13;
                g.tick(16); g.push16(0x417E); g.pc = 0x2A81; return;
            }
            0x417E => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.write8(0xFFDC, g.a);
                g.tick(12); g.set_hl(0x41D1);
                g.pc = 0x4186;
                if g.should_yield() { return; }
            }
            0x4186 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFDC);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4191;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x418D;
                if g.should_yield() { return; }
                continue;
            }
            0x418D => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x4186;
                if g.should_yield() { return; }
                continue;
            }
            0x4191 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD746);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                g.tick(8);
                g.a = g.a & 0xF7;
                g.tick(12); g.write8(0xD746, g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41B6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41A0;
                if g.should_yield() { return; }
                continue;
            }
            0x41A0 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x41CC);
                g.tick(16); g.push16(0x41A7); g.pc = 0x3C36; return;
            }
            0x41A7 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x41AB); g.pc = 0x3C36; return;
            }
            0x41AB => {
                g.tick(8); g.b = 0x1F;
                g.tick(12); g.set_hl(0x50D6);
                g.tick(16); g.push16(0x41B3); g.pc = 0x3E84; return;
            }
            0x41B3 => {
                g.tick(16);
                g.pc = 0x3852;
                return;
            }
            0x41B6 => {
                g.tick(12); g.set_de(0xCC5B);
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFFDC);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.pc = 0x41C1;
                if g.should_yield() { return; }
            }
            0x41C1 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x50);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41CA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41C6;
                if g.should_yield() { return; }
                continue;
            }
            0x41C6 => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12);
                g.pc = 0x41C1;
                if g.should_yield() { return; }
                continue;
            }
            0x41CA => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x425D => {
                g.tick(16); g.push16(0x4260); g.pc = 0x2156; return;
            }
            0x4260 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x427A => {
                g.tick(12); g.set_hl(0x4F12);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x4282); g.pc = 0x3E84; return;
            }
            0x4282 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x42C3 => {
                g.tick(16); g.push16(0x42C6); g.pc = 0x3C29; return;
            }
            0x42C6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4350 => {
                g.tick(16); g.push16(0x4353); g.pc = 0x4366; return;
            }
            0x4353 => {
                g.tick(16); g.push16(0x4356); g.pc = 0x3C29; return;
            }
            0x4356 => {
                g.tick(12); g.set_hl(0x43D5);
                g.tick(12); g.set_de(0x43C7);
                g.tick(12); g.a = g.read8(0xD639);
                g.tick(16); g.push16(0x4362); g.pc = 0x30FC; return;
            }
            0x4362 => {
                g.tick(12); g.write8(0xD639, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4366 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x436E;
                if g.should_yield() { return; }
                continue;
            }
            0x436E => {
                g.tick(12); g.a = g.read8(0xD795);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x438D;
                    return;
                }
                g.tick(8);
                g.pc = 0x4375;
                if g.should_yield() { return; }
                continue;
            }
            0x4375 => {
                g.tick(12); g.set_bc(0x060C);
                g.tick(16); g.push16(0x437B); g.pc = 0x43AC; return;
            }
            0x437B => {
                g.tick(12); g.set_bc(0x0308);
                g.tick(16); g.push16(0x4381); g.pc = 0x43A5; return;
            }
            0x4381 => {
                g.tick(12); g.set_bc(0x080A);
                g.tick(16); g.push16(0x4387); g.pc = 0x43A5; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_11_4387(g: &mut Gb) {
    loop {
        match g.pc {
            0x4387 => {
                g.tick(12); g.set_bc(0x0D0D);
                g.tick(16);
                g.pc = 0x43A5;
                if g.should_yield() { return; }
                continue;
            }
            0x438D => {
                g.tick(12); g.set_bc(0x060C);
                g.tick(16); g.push16(0x4393); g.pc = 0x43A5; return;
            }
            0x4393 => {
                g.tick(12); g.set_bc(0x0308);
                g.tick(16); g.push16(0x4399); g.pc = 0x43AC; return;
            }
            0x4399 => {
                g.tick(12); g.set_bc(0x080A);
                g.tick(16); g.push16(0x439F); g.pc = 0x43AC; return;
            }
            0x439F => {
                g.tick(12); g.set_bc(0x0D0D);
                g.tick(16);
                g.pc = 0x43AC;
                if g.should_yield() { return; }
                continue;
            }
            0x43A5 => {
                g.tick(8); g.a = 0x2D;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12);
                g.pc = 0x43B1;
                if g.should_yield() { return; }
                continue;
            }
            0x43AC => {
                g.tick(8); g.a = 0x0E;
                g.tick(12); g.write8(0xD09E, g.a);
                g.pc = 0x43B1;
                if g.should_yield() { return; }
            }
            0x43B1 => {
                g.tick(8); g.a = 0x17;
                g.tick(16); g.push16(0x43B6); g.pc = 0x3EB4; return;
            }
            0x43B6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x43B7 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x43BD;
                if g.should_yield() { return; }
                continue;
            }
            0x43BD => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16);
                g.pc = 0x2817;
                return;
            }
            0x43E3 => {
                g.tick(12); g.set_hl(0x43D5);
                g.tick(16); g.push16(0x43E9); g.pc = 0x3168; return;
            }
            0x43E9 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x457D => {
                g.tick(16); g.push16(0x4580); g.pc = 0x3C29; return;
            }
            0x4580 => {
                g.tick(12); g.set_hl(0x45A6);
                g.tick(12); g.set_de(0x4590);
                g.tick(12); g.a = g.read8(0xD620);
                g.tick(16); g.push16(0x458C); g.pc = 0x30FC; return;
            }
            0x458C => {
                g.tick(12); g.write8(0xD620, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x45FC => {
                g.tick(12); g.set_hl(0x45A6);
                g.tick(12);
                g.pc = 0x4623;
                if g.should_yield() { return; }
                continue;
            }
            0x4602 => {
                g.tick(12); g.set_hl(0x45B2);
                g.tick(12);
                g.pc = 0x4623;
                if g.should_yield() { return; }
                continue;
            }
            0x4608 => {
                g.tick(12); g.set_hl(0x45BE);
                g.tick(12);
                g.pc = 0x4623;
                if g.should_yield() { return; }
                continue;
            }
            0x460E => {
                g.tick(12); g.set_hl(0x45CA);
                g.tick(12);
                g.pc = 0x4623;
                if g.should_yield() { return; }
                continue;
            }
            0x4614 => {
                g.tick(12); g.set_hl(0x45D6);
                g.tick(12);
                g.pc = 0x4623;
                if g.should_yield() { return; }
                continue;
            }
            0x461A => {
                g.tick(12); g.set_hl(0x45E2);
                g.tick(12);
                g.pc = 0x4623;
                if g.should_yield() { return; }
                continue;
            }
            0x4620 => {
                g.tick(12); g.set_hl(0x45EE);
                g.pc = 0x4623;
                if g.should_yield() { return; }
            }
            0x4623 => {
                g.tick(16); g.push16(0x4626); g.pc = 0x3168; return;
            }
            0x4626 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x488A => {
                g.tick(16); g.push16(0x488D); g.pc = 0x3C29; return;
            }
            0x488D => {
                g.tick(12); g.set_hl(0xD7E6);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCD60);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x48DC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x489B;
                if g.should_yield() { return; }
                continue;
            }
            0x489B => {
                g.tick(12); g.set_hl(0x48E7);
                g.tick(16); g.push16(0x48A1); g.pc = 0x34E1; return;
            }
            0x48A1 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x48A2;
                if g.should_yield() { return; }
                continue;
            }
            0x48A2 => {
                g.tick(12); g.set_hl(0xD7E7);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x48BA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x48AC;
                if g.should_yield() { return; }
                continue;
            }
            0x48AC => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xDF;
                g.tick(12); g.write8(0xD078, g.a);
                g.tick(8); g.a = 0xE1;
                g.tick(12); g.write8(0xD079, g.a);
                g.tick(12);
                g.pc = 0x48C6;
                if g.should_yield() { return; }
                continue;
            }
            0x48BA => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xE0;
                g.tick(12); g.write8(0xD078, g.a);
                g.tick(8); g.a = 0xE2;
                g.tick(12); g.write8(0xD079, g.a);
                g.pc = 0x48C6;
                if g.should_yield() { return; }
            }
            0x48C6 => {
                g.tick(12); g.a = g.read8(0xD078);
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x48D1); g.pc = 0x3EB4; return;
            }
            0x48D1 => {
                g.tick(12); g.a = g.read8(0xD079);
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x48DC => {
                g.tick(8); g.a = 0x9F;
                g.tick(12); g.write8(0xD71C, g.a);
                g.pc = 0x48E1;
                return;
            }
            0x48DF => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(8); g.push16(0x48E1); g.pc = 0x0010; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_11_48e1(g: &mut Gb) {
    loop {
        match g.pc {
            0x48E1 => {
                g.tick(12); g.set_hl(0x48E7);
                g.tick(16);
                g.pc = 0x6BF3;
                return;
            }
            0x49CB => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x4A19 => {
                g.tick(16); g.push16(0x4A1C); g.pc = 0x4A2F; return;
            }
            0x4A1C => {
                g.tick(16); g.push16(0x4A1F); g.pc = 0x3C29; return;
            }
            0x4A1F => {
                g.tick(12); g.set_hl(0x4AD8);
                g.tick(12); g.set_de(0x4A4A);
                g.tick(12); g.a = g.read8(0xD63F);
                g.tick(16); g.push16(0x4A2B); g.pc = 0x30FC; return;
            }
            0x4A2B => {
                g.tick(12); g.write8(0xD63F, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4A2F => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4A37;
                if g.should_yield() { return; }
                continue;
            }
            0x4A37 => {
                g.tick(12); g.set_hl(0xD812);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4A3D;
                if g.should_yield() { return; }
                continue;
            }
            0x4A3D => {
                g.tick(8); g.a = 0x1D;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0503);
                g.tick(8); g.a = 0x17;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x4B0A => {
                g.tick(12); g.set_hl(0x4AD8);
                g.tick(16); g.push16(0x4B10); g.pc = 0x3168; return;
            }
            0x4B10 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4B14 => {
                g.tick(12); g.set_hl(0x4AE4);
                g.tick(16); g.push16(0x4B1A); g.pc = 0x3168; return;
            }
            0x4B1A => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4B1E => {
                g.tick(12); g.set_hl(0x4AF0);
                g.tick(16); g.push16(0x4B24); g.pc = 0x3168; return;
            }
            0x4B24 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4B28 => {
                g.tick(12); g.set_hl(0x4AFC);
                g.tick(16); g.push16(0x4B2E); g.pc = 0x3168; return;
            }
            0x4B2E => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4C6A => {
                g.tick(16); g.push16(0x4C6D); g.pc = 0x4C80; return;
            }
            0x4C6D => {
                g.tick(16); g.push16(0x4C70); g.pc = 0x3C29; return;
            }
            0x4C70 => {
                g.tick(12); g.set_hl(0x4CC2);
                g.tick(12); g.set_de(0x4CAE);
                g.tick(12); g.a = g.read8(0xD630);
                g.tick(16); g.push16(0x4C7C); g.pc = 0x30FC; return;
            }
            0x4C7C => {
                g.tick(12); g.write8(0xD630, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C80 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4C88;
                if g.should_yield() { return; }
                continue;
            }
            0x4C88 => {
                g.tick(12); g.a = g.read8(0xD814);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CA1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C8F;
                if g.should_yield() { return; }
                continue;
            }
            0x4C8F => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C97;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C93;
                if g.should_yield() { return; }
                continue;
            }
            0x4C93 => {
                g.tick(8); g.a = 0x54;
                g.tick(12);
                g.pc = 0x4CA3;
                if g.should_yield() { return; }
                continue;
            }
            0x4C97 => {
                g.tick(8); g.a = 0xAD;
                g.tick(16); g.push16(0x4C9C); g.pc = 0x2238; return;
            }
            0x4C9C => {
                g.tick(12); g.set_hl(0xD814);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                g.pc = 0x4CA1;
                if g.should_yield() { return; }
            }
            0x4CA1 => {
                g.tick(8); g.a = 0x0E;
                g.pc = 0x4CA3;
                if g.should_yield() { return; }
            }
            0x4CA3 => {
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x080C);
                g.tick(8); g.a = 0x17;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x4D00 => {
                g.tick(12); g.set_hl(0x4CC2);
                g.tick(16); g.push16(0x4D06); g.pc = 0x3168; return;
            }
            0x4D06 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4D0A => {
                g.tick(12); g.set_hl(0x4CCE);
                g.tick(16); g.push16(0x4D10); g.pc = 0x3168; return;
            }
            0x4D10 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4D14 => {
                g.tick(12); g.set_hl(0x4CDA);
                g.tick(16); g.push16(0x4D1A); g.pc = 0x3168; return;
            }
            0x4D1A => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4D1E => {
                g.tick(12); g.set_hl(0x4CE6);
                g.tick(16); g.push16(0x4D24); g.pc = 0x3168; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_11_4d24(g: &mut Gb) {
    loop {
        match g.pc {
            0x4D24 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4D28 => {
                g.tick(12); g.set_hl(0x4CF2);
                g.tick(16); g.push16(0x4D2E); g.pc = 0x3168; return;
            }
            0x4D2E => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4EC7 => {
                g.tick(16); g.push16(0x4ECA); g.pc = 0x3C29; return;
            }
            0x4ECA => {
                g.tick(12); g.set_hl(0x5171);
                g.tick(12); g.set_de(0x4EDA);
                g.tick(12); g.a = g.read8(0xD631);
                g.tick(16); g.push16(0x4ED6); g.pc = 0x30FC; return;
            }
            0x4ED6 => {
                g.tick(12); g.write8(0xD631, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5077 => {
                g.tick(12); g.a = g.read8(0xC102);
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0x5123);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xC102, g.a);
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(8); g.alu_cp(0x16);
                g.tick(12); g.set_hl(0x50C3);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5096;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5093;
                if g.should_yield() { return; }
                continue;
            }
            0x5093 => {
                g.tick(12); g.set_hl(0x50F3);
                g.pc = 0x5096;
                if g.should_yield() { return; }
            }
            0x5096 => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50A1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x509D;
                if g.should_yield() { return; }
                continue;
            }
            0x509D => {
                g.tick(12); g.set_de(0x0018);
                g.tick(8); g.alu_add_hl(g.de());
                g.pc = 0x50A1;
                if g.should_yield() { return; }
            }
            0x50A1 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.set_bc(0x0000);
                g.pc = 0x50A6;
                if g.should_yield() { return; }
            }
            0x50A6 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(16); g.push16(0x50B8); g.pc = 0x15FE; return;
            }
            0x50B8 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = 0x06;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50A6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50C2;
                if g.should_yield() { return; }
                continue;
            }
            0x50C2 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x517F => {
                g.tick(12); g.set_hl(0x5171);
                g.tick(16); g.push16(0x5185); g.pc = 0x3168; return;
            }
            0x5185 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x52C5 => {
                g.tick(16); g.push16(0x52C8); g.pc = 0x3C29; return;
            }
            0x52C8 => {
                g.tick(12); g.set_hl(0x53A2);
                g.tick(12); g.set_de(0x52D8);
                g.tick(12); g.a = g.read8(0xD632);
                g.tick(16); g.push16(0x52D4); g.pc = 0x30FC; return;
            }
            0x52D4 => {
                g.tick(12); g.write8(0xD632, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x53BC => {
                g.tick(12); g.set_hl(0x53A2);
                g.tick(16); g.push16(0x53C2); g.pc = 0x3168; return;
            }
            0x53C2 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x53D5 => {
                g.tick(12); g.set_hl(0x53AE);
                g.tick(16); g.push16(0x53DB); g.pc = 0x3168; return;
            }
            0x53DB => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x54FD => {
                g.tick(16); g.push16(0x5500); g.pc = 0x3C29; return;
            }
            0x5500 => {
                g.tick(12); g.set_hl(0x5779);
                g.tick(12); g.set_de(0x5530);
                g.tick(12); g.a = g.read8(0xD633);
                g.tick(16); g.push16(0x550C); g.pc = 0x30FC; return;
            }
            0x550C => {
                g.tick(12); g.write8(0xD633, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x57C5 => {
                g.tick(12); g.a = g.read8(0xD81A);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x57FB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x57CD;
                if g.should_yield() { return; }
                continue;
            }
            0x57CD => {
                g.tick(12); g.set_hl(0x5804);
                g.tick(16); g.push16(0x57D3); g.pc = 0x3C36; return;
            }
            0x57D3 => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5809);
                g.tick(12); g.set_de(0x5809);
                g.tick(16); g.push16(0x57E3); g.pc = 0x32F0; return;
            }
            0x57E3 => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x57EB); g.pc = 0x3306; return;
            }
            0x57EB => {
                g.tick(16); g.push16(0x57EE); g.pc = 0x3273; return;
            }
            0x57EE => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD633, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(12);
                g.pc = 0x5801;
                if g.should_yield() { return; }
                continue;
            }
            0x57FB => {
                g.tick(12); g.set_hl(0x580E);
                g.tick(16); g.push16(0x5801); g.pc = 0x3C36; return;
            }
            0x5801 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5814 => {
                g.tick(12); g.set_hl(0x5779);
                g.tick(16); g.push16(0x581A); g.pc = 0x3168; return;
            }
            0x581A => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_11_5964(g: &mut Gb) {
    loop {
        match g.pc {
            0x5964 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(8); g.push16(g.hl());
                if !g.flag_z() {
                    g.tick(16); g.push16(0x596F); g.pc = 0x5980; return;
                }
                g.tick(12);
                g.pc = 0x596F;
                if g.should_yield() { return; }
                continue;
            }
            0x596F => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x5977); g.pc = 0x59B3; return;
                }
                g.tick(12);
                g.pc = 0x5977;
                if g.should_yield() { return; }
                continue;
            }
            0x5977 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF0C, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5980 => {
                g.tick(12); g.set_hl(0xD3AE);
                g.tick(12); g.a = g.read8(0xD73A);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD73B);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16); g.push16(0x598E); g.pc = 0x598E; return;
            }
            0x598E => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5995 => {
                g.tick(12); g.set_hl(0x59A8);
                g.tick(16); g.push16(0x599B); g.pc = 0x293D; return;
            }
            0x599B => {
                g.tick(12); g.set_hl(0x59AD);
                g.tick(12); g.set_de(0xCC5B);
                g.tick(12); g.set_bc(0x0006);
                g.tick(16); g.push16(0x59A7); g.pc = 0x00B1; return;
            }
            0x59A7 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59B3 => {
                g.tick(16); g.push16(0x59B6); g.pc = 0x3DDB; return;
            }
            0x59B6 => {
                g.tick(8); g.b = 0x1D;
                g.tick(12); g.set_hl(0x5F07);
                g.tick(16); g.push16(0x59BE); g.pc = 0x3E84; return;
            }
            0x59BE => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59C2 => {
                g.tick(8); g.b = 0x4A;
                g.tick(16); g.push16(0x59C7); g.pc = 0x3422; return;
            }
            0x59C7 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59D6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59C9;
                if g.should_yield() { return; }
                continue;
            }
            0x59C9 => {
                g.tick(16); g.push16(0x59CC); g.pc = 0x5995; return;
            }
            0x59CC => {
                g.tick(12); g.set_hl(0x59AD);
                g.tick(8); g.a = 0x61;
                g.tick(16); g.push16(0x59D4); g.pc = 0x3EB4; return;
            }
            0x59D4 => {
                g.tick(12);
                g.pc = 0x59DC;
                if g.should_yield() { return; }
                continue;
            }
            0x59D6 => {
                g.tick(12); g.set_hl(0x59DF);
                g.tick(16); g.push16(0x59DC); g.pc = 0x3C36; return;
            }
            0x59DC => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5A14 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(8); g.push16(g.hl());
                if !g.flag_z() {
                    g.tick(16); g.push16(0x5A1F); g.pc = 0x5A30; return;
                }
                g.tick(12);
                g.pc = 0x5A1F;
                if g.should_yield() { return; }
                continue;
            }
            0x5A1F => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x5A27); g.pc = 0x5A7B; return;
                }
                g.tick(12);
                g.pc = 0x5A27;
                if g.should_yield() { return; }
                continue;
            }
            0x5A27 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF0C, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A30 => {
                g.tick(12); g.set_hl(0xD3AE);
                g.tick(12); g.a = g.read8(0xD73A);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD73B);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16); g.push16(0x5A3E); g.pc = 0x5A3E; return;
            }
            0x5A3E => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A45 => {
                g.tick(12); g.set_hl(0x5A58);
                g.tick(16); g.push16(0x5A4B); g.pc = 0x293D; return;
            }
            0x5A4B => {
                g.tick(12); g.set_hl(0x5A65);
                g.tick(12); g.set_de(0xCC5B);
                g.tick(12); g.set_bc(0x0016);
                g.tick(16); g.push16(0x5A57); g.pc = 0x00B1; return;
            }
            0x5A57 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A7B => {
                g.tick(16); g.push16(0x5A7E); g.pc = 0x3DDB; return;
            }
            0x5A7E => {
                g.tick(8); g.b = 0x1D;
                g.tick(12); g.set_hl(0x5F07);
                g.tick(16); g.push16(0x5A86); g.pc = 0x3E84; return;
            }
            0x5A86 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A8A => {
                g.tick(16); g.push16(0x5A8D); g.pc = 0x5A45; return;
            }
            0x5A8D => {
                g.tick(12); g.set_hl(0x5A65);
                g.tick(8); g.a = 0x61;
                g.tick(16); g.push16(0x5A95); g.pc = 0x3EB4; return;
            }
            0x5A95 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5ABF => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x5BFF => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x5E06 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x5F41 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_11_5f7e(g: &mut Gb) {
    loop {
        match g.pc {
            0x5F7E => {
                g.tick(16); g.push16(0x5F81); g.pc = 0x3C29; return;
            }
            0x5F81 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5FC9 => {
                g.tick(16); g.push16(0x5FCC); g.pc = 0x3C29; return;
            }
            0x5FCC => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6014 => {
                g.tick(16); g.push16(0x6017); g.pc = 0x3C29; return;
            }
            0x6017 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x605F => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x614D => {
                g.tick(16); g.push16(0x6150); g.pc = 0x3C29; return;
            }
            0x6150 => {
                g.tick(12); g.set_hl(0x6170);
                g.tick(12); g.set_de(0x6160);
                g.tick(12); g.a = g.read8(0xD64F);
                g.tick(16); g.push16(0x615C); g.pc = 0x30FC; return;
            }
            0x615C => {
                g.tick(12); g.write8(0xD64F, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x617E => {
                g.tick(12); g.set_hl(0x6170);
                g.tick(16); g.push16(0x6184); g.pc = 0x3168; return;
            }
            0x6184 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x625A => {
                g.tick(16); g.push16(0x625D); g.pc = 0x3C29; return;
            }
            0x625D => {
                g.tick(12); g.set_hl(0x6283);
                g.tick(12); g.set_de(0x626D);
                g.tick(12); g.a = g.read8(0xD61F);
                g.tick(16); g.push16(0x6269); g.pc = 0x30FC; return;
            }
            0x6269 => {
                g.tick(12); g.write8(0xD61F, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x62E5 => {
                g.tick(12); g.set_hl(0x6283);
                g.tick(16); g.push16(0x62EB); g.pc = 0x3168; return;
            }
            0x62EB => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x62EF => {
                g.tick(12); g.set_hl(0x628F);
                g.tick(16); g.push16(0x62F5); g.pc = 0x3168; return;
            }
            0x62F5 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x62F9 => {
                g.tick(12); g.set_hl(0x629B);
                g.tick(16); g.push16(0x62FF); g.pc = 0x3168; return;
            }
            0x62FF => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6303 => {
                g.tick(12); g.set_hl(0x62A7);
                g.tick(16); g.push16(0x6309); g.pc = 0x3168; return;
            }
            0x6309 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x630D => {
                g.tick(12); g.set_hl(0x62B3);
                g.tick(16); g.push16(0x6313); g.pc = 0x3168; return;
            }
            0x6313 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6317 => {
                g.tick(12); g.set_hl(0x62BF);
                g.tick(16); g.push16(0x631D); g.pc = 0x3168; return;
            }
            0x631D => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6321 => {
                g.tick(12); g.set_hl(0x62CB);
                g.tick(16); g.push16(0x6327); g.pc = 0x3168; return;
            }
            0x6327 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x632B => {
                g.tick(12); g.set_hl(0x62D7);
                g.tick(16); g.push16(0x6331); g.pc = 0x3168; return;
            }
            0x6331 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6584 => {
                g.tick(16); g.push16(0x6587); g.pc = 0x3C29; return;
            }
            0x6587 => {
                g.tick(12); g.set_hl(0xCD60);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65D1;
                    return;
                }
                g.tick(8);
                g.pc = 0x6590;
                if g.should_yield() { return; }
                continue;
            }
            0x6590 => {
                g.tick(12); g.set_hl(0x65DC);
                g.tick(16); g.push16(0x6596); g.pc = 0x34E1; return;
            }
            0x6596 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6597;
                if g.should_yield() { return; }
                continue;
            }
            0x6597 => {
                g.tick(12); g.set_hl(0xD87E);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65AF;
                    return;
                }
                g.tick(8);
                g.pc = 0x65A1;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_11_65a1(g: &mut Gb) {
    loop {
        match g.pc {
            0x65A1 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xE1;
                g.tick(12); g.write8(0xD078, g.a);
                g.tick(8); g.a = 0xE3;
                g.tick(12); g.write8(0xD079, g.a);
                g.tick(12);
                g.pc = 0x65BB;
                if g.should_yield() { return; }
                continue;
            }
            0x65AF => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xE2;
                g.tick(12); g.write8(0xD078, g.a);
                g.tick(8); g.a = 0xE4;
                g.tick(12); g.write8(0xD079, g.a);
                g.pc = 0x65BB;
                if g.should_yield() { return; }
            }
            0x65BB => {
                g.tick(12); g.a = g.read8(0xD078);
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x65C6); g.pc = 0x3EB4; return;
            }
            0x65C6 => {
                g.tick(12); g.a = g.read8(0xD079);
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x65D1 => {
                g.tick(8); g.a = 0xA0;
                g.tick(12); g.write8(0xD71C, g.a);
                g.tick(12); g.set_hl(0x65DC);
                g.tick(16);
                g.pc = 0x6BF3;
                return;
            }
            0x66C0 => {
                g.tick(16); g.push16(0x66C3); g.pc = 0x3C29; return;
            }
            0x66C3 => {
                g.tick(12); g.set_hl(0xCD60);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x670D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x66CC;
                if g.should_yield() { return; }
                continue;
            }
            0x66CC => {
                g.tick(12); g.set_hl(0x6718);
                g.tick(16); g.push16(0x66D2); g.pc = 0x34E1; return;
            }
            0x66D2 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x66D3;
                if g.should_yield() { return; }
                continue;
            }
            0x66D3 => {
                g.tick(12); g.set_hl(0xD87F);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x66EB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x66DD;
                if g.should_yield() { return; }
                continue;
            }
            0x66DD => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xE3;
                g.tick(12); g.write8(0xD078, g.a);
                g.tick(8); g.a = 0xE7;
                g.tick(12); g.write8(0xD079, g.a);
                g.tick(12);
                g.pc = 0x66F7;
                if g.should_yield() { return; }
                continue;
            }
            0x66EB => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xE4;
                g.tick(12); g.write8(0xD078, g.a);
                g.tick(8); g.a = 0xE8;
                g.tick(12); g.write8(0xD079, g.a);
                g.pc = 0x66F7;
                if g.should_yield() { return; }
            }
            0x66F7 => {
                g.tick(12); g.a = g.read8(0xD078);
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x6702); g.pc = 0x3EB4; return;
            }
            0x6702 => {
                g.tick(12); g.a = g.read8(0xD079);
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x670D => {
                g.tick(8); g.a = 0xA1;
                g.tick(12); g.write8(0xD71C, g.a);
                g.tick(12); g.set_hl(0x6718);
                g.tick(16);
                g.pc = 0x6BF3;
                return;
            }
            0x67FC => {
                g.tick(16); g.push16(0x67FF); g.pc = 0x3C29; return;
            }
            0x67FF => {
                g.tick(12); g.set_hl(0xCD60);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x684B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6808;
                if g.should_yield() { return; }
                continue;
            }
            0x6808 => {
                g.tick(12); g.set_hl(0x6865);
                g.tick(16); g.push16(0x680E); g.pc = 0x34E1; return;
            }
            0x680E => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x680F;
                if g.should_yield() { return; }
                continue;
            }
            0x680F => {
                g.tick(12); g.set_hl(0xD880);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6827;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6819;
                if g.should_yield() { return; }
                continue;
            }
            0x6819 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xE5;
                g.tick(12); g.write8(0xD078, g.a);
                g.tick(8); g.a = 0xE9;
                g.tick(12); g.write8(0xD079, g.a);
                g.tick(12);
                g.pc = 0x6833;
                if g.should_yield() { return; }
                continue;
            }
            0x6827 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xE6;
                g.tick(12); g.write8(0xD078, g.a);
                g.tick(8); g.a = 0xEA;
                g.tick(12); g.write8(0xD079, g.a);
                g.pc = 0x6833;
                if g.should_yield() { return; }
            }
            0x6833 => {
                g.tick(12); g.a = g.read8(0xD078);
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x683E); g.pc = 0x3EB4; return;
            }
            0x683E => {
                g.tick(12); g.a = g.read8(0xD079);
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x6849); g.pc = 0x3EB4; return;
            }
            0x6849 => {
                g.tick(12);
                g.pc = 0x685C;
                if g.should_yield() { return; }
                continue;
            }
            0x684B => {
                g.tick(8); g.a = 0xA2;
                g.tick(12); g.write8(0xD71C, g.a);
                g.tick(12); g.set_hl(0x6865);
                g.tick(16); g.push16(0x6856); g.pc = 0x6BF3; return;
            }
            0x6856 => {
                g.tick(12); g.a = g.read8(0xD731);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x685C;
                if g.should_yield() { return; }
                continue;
            }
            0x685C => {
                g.tick(12); g.set_hl(0x686A);
                g.tick(12); g.a = g.read8(0xD665);
                g.tick(16);
                g.pc = 0x3D93;
                return;
            }
            0x6872 => {
                g.tick(12); g.a = g.read8(0xD87F);
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x687A;
                if g.should_yield() { return; }
                continue;
            }
            0x687A => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_cp(0x08);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6880;
                if g.should_yield() { return; }
                continue;
            }
            0x6880 => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x0F);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6886;
                if g.should_yield() { return; }
                continue;
            }
            0x6886 => {
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(12); g.set_de(0x68A1);
                g.tick(16); g.push16(0x688F); g.pc = 0x3509; return;
            }
            0x688F => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(16); g.push16(0x6896); g.pc = 0x3415; return;
            }
            0x6896 => {
                g.tick(12); g.set_hl(0xD732);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD665, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x68A8 => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x68AD;
                if g.should_yield() { return; }
                continue;
            }
            0x68AD => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD665, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_11_68b3(g: &mut Gb) {
    loop {
        match g.pc {
            0x68B3 => {
                g.tick(12); g.a = g.read8(0xD87F);
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x68BB;
                if g.should_yield() { return; }
                continue;
            }
            0x68BB => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x12);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x68CD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x68C2;
                if g.should_yield() { return; }
                continue;
            }
            0x68C2 => {
                g.tick(8); g.alu_cp(0x13);
                g.tick(8); g.a = 0x00;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x68EA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x68C8;
                if g.should_yield() { return; }
                continue;
            }
            0x68C8 => {
                g.tick(12); g.set_de(0x68EE);
                g.tick(12);
                g.pc = 0x68D0;
                if g.should_yield() { return; }
                continue;
            }
            0x68CD => {
                g.tick(12); g.set_de(0x68F7);
                g.pc = 0x68D0;
                if g.should_yield() { return; }
            }
            0x68D0 => {
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(16); g.push16(0x68D6); g.pc = 0x3509; return;
            }
            0x68D6 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC206, g.a);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD732);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x03;
                g.pc = 0x68EA;
                if g.should_yield() { return; }
            }
            0x68EA => {
                g.tick(12); g.write8(0xD665, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x68FE => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6903;
                if g.should_yield() { return; }
                continue;
            }
            0x6903 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD665, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6A08 => {
                g.tick(16); g.push16(0x6A0B); g.pc = 0x3C29; return;
            }
            0x6A0B => {
                g.tick(12); g.a = g.read8(0xD667);
                g.tick(12); g.set_hl(0x6A1F);
                g.tick(16);
                g.pc = 0x3D93;
                return;
            }
            0x6A14 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xD667, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6A29 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6A14;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6A30;
                if g.should_yield() { return; }
                continue;
            }
            0x6A30 => {
                g.tick(16); g.push16(0x6A33); g.pc = 0x3211; return;
            }
            0x6A33 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD667, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6A39 => {
                g.tick(12); g.a = g.read8(0xD87F);
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6A41;
                if g.should_yield() { return; }
                continue;
            }
            0x6A41 => {
                g.tick(12); g.set_hl(0x6A70);
                g.tick(16); g.push16(0x6A47); g.pc = 0x34BC; return;
            }
            0x6A47 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6A48;
                if g.should_yield() { return; }
                continue;
            }
            0x6A48 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6A58;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6A4F;
                if g.should_yield() { return; }
                continue;
            }
            0x6A4F => {
                g.tick(8); g.a = 0x40;
                g.tick(12); g.write8(0xCCD4, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12);
                g.pc = 0x6A5A;
                if g.should_yield() { return; }
                continue;
            }
            0x6A58 => {
                g.tick(8); g.a = 0x01;
                g.pc = 0x6A5A;
                if g.should_yield() { return; }
            }
            0x6A5A => {
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(8); g.a = 0x40;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(16); g.push16(0x6A65); g.pc = 0x3415; return;
            }
            0x6A65 => {
                g.tick(12); g.set_hl(0xD732);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFB; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD667, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6A79 => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6A7E;
                if g.should_yield() { return; }
                continue;
            }
            0x6A7E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD667, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6A88 => {
                g.tick(12); g.a = g.read8(0xD880);
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_cp(0x03);
                g.tick(8); g.a = 0x00;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6ABB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6A93;
                if g.should_yield() { return; }
                continue;
            }
            0x6A93 => {
                g.tick(12); g.set_hl(0x6ABF);
                g.tick(16); g.push16(0x6A99); g.pc = 0x34BC; return;
            }
            0x6A99 => {
                g.tick(8); g.a = 0x00;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6ABB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6A9D;
                if g.should_yield() { return; }
                continue;
            }
            0x6A9D => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6AA9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6AA4;
                if g.should_yield() { return; }
                continue;
            }
            0x6AA4 => {
                g.tick(12); g.set_de(0x6ACB);
                g.tick(12);
                g.pc = 0x6AAC;
                if g.should_yield() { return; }
                continue;
            }
            0x6AA9 => {
                g.tick(12); g.set_de(0x6AC4);
                g.pc = 0x6AAC;
                if g.should_yield() { return; }
            }
            0x6AAC => {
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(16); g.push16(0x6AB2); g.pc = 0x3509; return;
            }
            0x6AB2 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(16); g.push16(0x6AB9); g.pc = 0x3415; return;
            }
            0x6AB9 => {
                g.tick(8); g.a = 0x03;
                g.pc = 0x6ABB;
                if g.should_yield() { return; }
            }
            0x6ABB => {
                g.tick(12); g.write8(0xD667, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

