// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x00 (part 6).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_00_2c48(g: &mut Gb) {
    loop {
        match g.pc {
            0x2C48 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x2B4D;
                    return;
                }
                g.tick(12);
                g.pc = 0x2C4D;
                if g.should_yield() { return; }
                continue;
            }
            0x2C4D => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(16);
                g.pc = 0x2B4D;
                return;
            }
            0x2C50 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.pc = 0x2C51;
                if g.should_yield() { return; }
            }
            0x2C51 => {
                g.tick(12); g.set_hl(0xC463);
                g.tick(12); g.set_bc(0x0103);
                g.tick(12); g.a = g.read8(0xCF93);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2C64;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2C5E;
                if g.should_yield() { return; }
                continue;
            }
            0x2C5E => {
                g.tick(12); g.set_hl(0xC45B);
                g.tick(12); g.set_bc(0x010B);
                g.pc = 0x2C64;
                if g.should_yield() { return; }
            }
            0x2C64 => {
                g.tick(16); g.push16(0x2C67); g.pc = 0x16F0; return;
            }
            0x2C67 => {
                g.tick(12); g.set_hl(0xC478);
                g.tick(12); g.a = g.read8(0xCF93);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2C74;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2C71;
                if g.should_yield() { return; }
                continue;
            }
            0x2C71 => {
                g.tick(12); g.set_hl(0xC470);
                g.pc = 0x2C74;
                if g.should_yield() { return; }
            }
            0x2C74 => {
                g.tick(12); g.set_de(0x2D28);
                g.tick(16); g.push16(0x2C7A); g.pc = 0x1723; return;
            }
            0x2C7A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF95, g.a);
                g.tick(16);
                g.pc = 0x2C9A;
                if g.should_yield() { return; }
                continue;
            }
            0x2C81 => {
                g.tick(16); g.push16(0x2C84); g.pc = 0x381E; return;
            }
            0x2C84 => {
                g.tick(8); g.a = g.read8(0xFFB3);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x2D1C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x2C8B;
                if g.should_yield() { return; }
                continue;
            }
            0x2C8B => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x2D21;
                    return;
                }
                g.tick(12);
                g.pc = 0x2C90;
                if g.should_yield() { return; }
                continue;
            }
            0x2C90 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2C9A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2C94;
                if g.should_yield() { return; }
                continue;
            }
            0x2C94 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2CAC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2C98;
                if g.should_yield() { return; }
                continue;
            }
            0x2C98 => {
                g.tick(12);
                g.pc = 0x2C81;
                if g.should_yield() { return; }
                continue;
            }
            0x2C9A => {
                g.tick(12); g.a = g.read8(0xCF96);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0xCF95);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2CB6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2CA7;
                if g.should_yield() { return; }
                continue;
            }
            0x2CA7 => {
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x2CB6;
                if g.should_yield() { return; }
                continue;
            }
            0x2CAC => {
                g.tick(12); g.set_hl(0xCF95);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2CB6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2CB2;
                if g.should_yield() { return; }
                continue;
            }
            0x2CB2 => {
                g.tick(12); g.a = g.read8(0xCF96);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x2CB6;
                if g.should_yield() { return; }
            }
            0x2CB6 => {
                g.tick(12); g.set_hl(0xC479);
                g.tick(12); g.a = g.read8(0xCF93);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2D10;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2CC0;
                if g.should_yield() { return; }
                continue;
            }
            0x2CC0 => {
                g.tick(8); g.c = 0x03;
                g.tick(12); g.a = g.read8(0xCF95);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0xFF9F);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x2CCD;
                if g.should_yield() { return; }
            }
            0x2CCD => {
                g.tick(12); g.set_de(0xFFA1);
                g.tick(12); g.set_hl(0xFF8D);
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.a = 0x0B;
                g.tick(16); g.push16(0x2CD9); g.pc = 0x3EB4; return;
            }
            0x2CD9 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2CCD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2CDD;
                if g.should_yield() { return; }
                continue;
            }
            0x2CDD => {
                g.tick(8); g.a = g.read8(0xFF8E);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2CFC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2CE2;
                if g.should_yield() { return; }
                continue;
            }
            0x2CE2 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFA2, g.a);
                g.tick(8); g.write8(0xFFA3, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFFA4, g.a);
                g.tick(8); g.a = 0x0D;
                g.tick(16); g.push16(0x2CF0); g.pc = 0x3EB4; return;
            }
            0x2CEA => {
                g.tick(4); let v_t = g.h; g.alu_and(v_t);
                g.tick(8); g.a = 0x0D;
                g.tick(16); g.push16(0x2CF0); g.pc = 0x3EB4; return;
            }
            0x2CF0 => {
                g.tick(8); g.a = g.read8(0xFFA2);
                g.tick(8); g.write8(0xFF9F, g.a);
                g.tick(8); g.a = g.read8(0xFFA3);
                g.tick(8); g.write8(0xFFA0, g.a);
                g.tick(8); g.a = g.read8(0xFFA4);
                g.tick(8); g.write8(0xFFA1, g.a);
                g.pc = 0x2CFC;
                if g.should_yield() { return; }
            }
            0x2CFC => {
                g.tick(12); g.set_hl(0xC474);
                g.tick(12); g.set_de(0x2D2C);
                g.tick(16); g.push16(0x2D05); g.pc = 0x1723; return;
            }
            0x2CFE => {
                if !g.flag_z() {
                    g.tick(16); g.push16(0x2D01); g.pc = 0x2C11; return;
                }
                g.tick(12);
                g.pc = 0x2D01;
                if g.should_yield() { return; }
                continue;
            }
            0x2D01 => {
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(16); g.push16(0x2D05); g.pc = 0x1723; return;
            }
            0x2D05 => {
                g.tick(12); g.set_de(0xFF9F);
                g.tick(8); g.c = 0xA3;
                g.tick(16); g.push16(0x2D0D); g.pc = 0x13AD; return;
            }
            0x2D0D => {
                g.tick(12); g.set_hl(0xC471);
                g.pc = 0x2D10;
                if g.should_yield() { return; }
            }
            0x2D10 => {
                g.tick(12); g.set_de(0xCF95);
                g.tick(12); g.set_bc(0x8102);
                g.tick(16); g.push16(0x2D19); g.pc = 0x3C5B; return;
            }
            0x2D19 => {
                g.tick(16);
                g.pc = 0x2C81;
                if g.should_yield() { return; }
                continue;
            }
            0x2D1C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_2d21(g: &mut Gb) {
    loop {
        match g.pc {
            0x2D21 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(8); g.a = 0xFF;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2D33 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(12); g.write8(0xD12C, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD12D, g.a);
                g.tick(12); g.write8(0xCC37, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB7, g.a);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x2D4C); g.pc = 0x35E8; return;
            }
            0x2D4C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2D52 => {
                g.tick(12); g.set_hl(0xC3E1);
                g.tick(12); g.set_bc(0x090E);
                g.tick(16); g.push16(0x2D5B); g.pc = 0x1692; return;
            }
            0x2D5B => {
                g.tick(12); g.a = g.read8(0xCF8A);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xCF8B);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCC36);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xCF93);
                g.tick(8); g.alu_cp(0x03);
                g.tick(4); let v_t = g.c; g.a = v_t;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2D73;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2D70;
                if g.should_yield() { return; }
                continue;
            }
            0x2D70 => {
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8);
                let v_r = g.cb_sla(g.c); g.c = v_r;
                g.pc = 0x2D73;
                if g.should_yield() { return; }
            }
            0x2D73 => {
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x2D78;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2D77;
                if g.should_yield() { return; }
                continue;
            }
            0x2D77 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x2D78;
                if g.should_yield() { return; }
            }
            0x2D78 => {
                g.tick(12); g.set_hl(0xC3F6);
                g.tick(8); g.b = 0x04;
                g.pc = 0x2D7D;
                if g.should_yield() { return; }
            }
            0x2D7D => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x2E86;
                    return;
                }
                g.tick(12);
                g.pc = 0x2D8A;
                if g.should_yield() { return; }
                continue;
            }
            0x2D8A => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.a = g.read8(0xCF93);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2D9E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2D95;
                if g.should_yield() { return; }
                continue;
            }
            0x2D95 => {
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2DC0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2D99;
                if g.should_yield() { return; }
                continue;
            }
            0x2D99 => {
                g.tick(16); g.push16(0x2D9C); g.pc = 0x2EC4; return;
            }
            0x2D9C => {
                g.tick(12);
                g.pc = 0x2DC3;
                if g.should_yield() { return; }
                continue;
            }
            0x2D9E => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD162);
                g.tick(12); g.a = g.read8(0xCF8A);
                g.tick(4); let v_t = g.l; g.alu_cp(v_t);
                g.tick(12); g.set_hl(0xD2B4);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2DAE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2DAB;
                if g.should_yield() { return; }
                continue;
            }
            0x2DAB => {
                g.tick(12); g.set_hl(0xDE05);
                g.pc = 0x2DAE;
                if g.should_yield() { return; }
            }
            0x2DAE => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0x04;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC36);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(16); g.push16(0x2DBD); g.pc = 0x139A; return;
            }
            0x2DBD => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x2DC3;
                if g.should_yield() { return; }
                continue;
            }
            0x2DC0 => {
                g.tick(16); g.push16(0x2DC3); g.pc = 0x2F4D; return;
            }
            0x2DC3 => {
                g.tick(16); g.push16(0x2DC6); g.pc = 0x1723; return;
            }
            0x2DC6 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xCF92);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2DE3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2DCE;
                if g.should_yield() { return; }
                continue;
            }
            0x2DCE => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); g.a = g.read8(g.de());
                g.tick(12); g.set_de(0x4494);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(16); g.push16(0x2DD9); g.pc = 0x37D2; return;
            }
            0x2DD9 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0019);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.c = 0xA3;
                g.tick(16); g.push16(0x2DE3); g.pc = 0x13AD; return;
            }
            0x2DE3 => {
                g.tick(12); g.a = g.read8(0xCF93);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2E27;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2DE9;
                if g.should_yield() { return; }
                continue;
            }
            0x2DE9 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD162);
                g.tick(12); g.a = g.read8(0xCF8A);
                g.tick(4); let v_t = g.l; g.alu_cp(v_t);
                g.tick(8); g.a = 0x00;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2DFB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2DF9;
                if g.should_yield() { return; }
                continue;
            }
            0x2DEA => {
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD162);
                g.tick(12); g.a = g.read8(0xCF8A);
                g.tick(4); let v_t = g.l; g.alu_cp(v_t);
                g.tick(8); g.a = 0x00;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2DFB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2DF9;
                if g.should_yield() { return; }
                continue;
            }
            0x2DF9 => {
                g.tick(8); g.a = 0x02;
                g.pc = 0x2DFB;
                if g.should_yield() { return; }
            }
            0x2DFB => {
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(12); g.set_hl(0xCF91);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0x04;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC36);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x2E0F); g.pc = 0x1132; return;
            }
            0x2E0F => {
                g.tick(12); g.a = g.read8(0xCC49);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2E1B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2E15;
                if g.should_yield() { return; }
                continue;
            }
            0x2E15 => {
                g.tick(12); g.a = g.read8(0xCF9A);
                g.tick(12); g.write8(0xCFB8, g.a);
                g.pc = 0x2E1B;
                if g.should_yield() { return; }
            }
            0x2E1B => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x001C);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(16); g.push16(0x2E23); g.pc = 0x1303; return;
            }
            0x2E23 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD11D, g.a);
                g.pc = 0x2E27;
                if g.should_yield() { return; }
            }
            0x2E27 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCF93);
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2E74;
                    return;
                }
                g.tick(8);
                g.pc = 0x2E31;
                if g.should_yield() { return; }
                continue;
            }
            0x2E31 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(16); g.push16(0x2E3A); g.pc = 0x3001; return;
            }
            0x2E3A => {
                g.tick(12); g.a = g.read8(0xD123);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2E61;
                    return;
                }
                g.tick(8);
                g.pc = 0x2E40;
                if g.should_yield() { return; }
                continue;
            }
            0x2E40 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x001C);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.a = 0xF1;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.push16(g.af());
                g.tick(4); g.a = g.read8(g.de());
                g.tick(12); g.write8(0xCF96, g.a);
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_de(0xD11D);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.set_bc(0x0102);
                g.tick(16); g.push16(0x2E5B); g.pc = 0x3C5B; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_2e5b(g: &mut Gb) {
    loop {
        match g.pc {
            0x2E5B => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x2E61;
                if g.should_yield() { return; }
            }
            0x2E61 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(12); g.a = g.read8(0xCC35);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2E74;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2E6C;
                if g.should_yield() { return; }
                continue;
            }
            0x2E6C => {
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2E74;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2E70;
                if g.should_yield() { return; }
                continue;
            }
            0x2E70 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.a = 0xEC;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.pc = 0x2E74;
                if g.should_yield() { return; }
            }
            0x2E74 => {
                g.tick(12); g.set_bc(0x0028);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x2D7D;
                    return;
                }
                g.tick(12);
                g.pc = 0x2E7E;
                if g.should_yield() { return; }
                continue;
            }
            0x2E7E => {
                g.tick(12); g.set_bc(0xFFF8);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.a = 0xEE;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2E86 => {
                g.tick(12); g.set_de(0x2E8C);
                g.tick(16);
                g.pc = 0x1723;
                return;
            }
            0x2E93 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x3A;
                g.tick(8); g.write8(0xFFB8, g.a);
                g.tick(12); g.write8(0x2000, g.a);
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0x4000);
                g.tick(8); g.c = 0x0A;
                g.tick(8); g.b = 0x00;
                g.tick(16); g.push16(0x2EAC); g.pc = 0x3A74; return;
            }
            0x2EAC => {
                g.tick(12); g.set_de(0xCD6D);
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_bc(0x000A);
                g.tick(16); g.push16(0x2EB6); g.pc = 0x00B1; return;
            }
            0x2EB6 => {
                g.tick(12); g.set_hl(0xCD77);
                g.tick(8); g.write8(g.hl(), 0x50);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFB8, g.a);
                g.tick(12); g.write8(0x2000, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2EC4 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.alu_cp(0xC4);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x2EDF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2ECD;
                if g.should_yield() { return; }
                continue;
            }
            0x2ECD => {
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD0B5, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD0B6, g.a);
                g.tick(16); g.push16(0x2EDD); g.pc = 0x3762; return;
            }
            0x2EDD => {
                g.tick(12);
                g.pc = 0x2EE2;
                if g.should_yield() { return; }
                continue;
            }
            0x2EDF => {
                g.tick(16); g.push16(0x2EE2); g.pc = 0x2EE8; return;
            }
            0x2EE2 => {
                g.tick(12); g.set_de(0xCD6D);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2EE8 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.alu_cp(0xC9);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x2F00;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2EF3;
                if g.should_yield() { return; }
                continue;
            }
            0x2EF3 => {
                g.tick(8); g.alu_add(0x05);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.set_hl(0x2F33);
                g.tick(12); g.set_bc(0x0002);
                g.tick(12);
                g.pc = 0x2F06;
                if g.should_yield() { return; }
                continue;
            }
            0x2F00 => {
                g.tick(12); g.set_hl(0x2F31);
                g.tick(12); g.set_bc(0x0002);
                g.pc = 0x2F06;
                if g.should_yield() { return; }
            }
            0x2F06 => {
                g.tick(12); g.set_de(0xCD6D);
                g.tick(16); g.push16(0x2F0C); g.pc = 0x00B1; return;
            }
            0x2F0C => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.alu_sub(0xC8);
                g.tick(8); g.b = 0xF6;
                g.pc = 0x2F13;
                if g.should_yield() { return; }
            }
            0x2F13 => {
                g.tick(8); g.alu_sub(0x0A);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x2F1A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2F17;
                if g.should_yield() { return; }
                continue;
            }
            0x2F17 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x2F13;
                if g.should_yield() { return; }
                continue;
            }
            0x2F1A => {
                g.tick(8); g.alu_add(0x0A);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x2F21;
                if g.should_yield() { return; }
            }
            0x2F21 => {
                g.tick(8); g.b = 0xF6;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.a = 0x50;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2F35 => {
                g.tick(8); g.alu_cp(0xC4);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x2F3C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2F39;
                if g.should_yield() { return; }
                continue;
            }
            0x2F39 => {
                g.tick(8); g.alu_cp(0xC9);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2F3C => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2F3E => {
                g.tick(12); g.set_hl(0x2F47);
                g.tick(12); g.set_de(0x0001);
                g.tick(16);
                g.pc = 0x3DA7;
                return;
            }
            0x2F4D => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD0B5, g.a);
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(8); g.a = 0x2F;
                g.tick(12); g.write8(0xD0B6, g.a);
                g.tick(16); g.push16(0x2F61); g.pc = 0x3762; return;
            }
            0x2F61 => {
                g.tick(12); g.set_de(0xCD6D);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2F66 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(16); g.push16(0x2F6F); g.pc = 0x0F8B; return;
            }
            0x2F6F => {
                g.tick(16); g.push16(0x2F72); g.pc = 0x0061; return;
            }
            0x2F72 => {
                g.tick(16); g.push16(0x2F75); g.pc = 0x36A3; return;
            }
            0x2F75 => {
                g.tick(16); g.push16(0x2F78); g.pc = 0x0B06; return;
            }
            0x2F78 => {
                g.tick(16); g.push16(0x2F7B); g.pc = 0x0828; return;
            }
            0x2F7B => {
                g.tick(16); g.push16(0x2F7E); g.pc = 0x007B; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_2f7e(g: &mut Gb) {
    loop {
        match g.pc {
            0x2F7E => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x2F82); g.pc = 0x3E7E; return;
            }
            0x2F82 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2F83 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(16); g.push16(0x2F8C); g.pc = 0x0F8B; return;
            }
            0x2F8C => {
                g.tick(16); g.push16(0x2F8F); g.pc = 0x0061; return;
            }
            0x2F8F => {
                g.tick(16); g.push16(0x2F92); g.pc = 0x0828; return;
            }
            0x2F92 => {
                g.tick(16); g.push16(0x2F95); g.pc = 0x007B; return;
            }
            0x2F95 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x2F99); g.pc = 0x3E7E; return;
            }
            0x2F99 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2F9A => {
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xEF; g.write8(g.hl(), v_t);
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x5014);
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x2FA7 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x3A;
                g.tick(16); g.push16(0x2FAF); g.pc = 0x3E7E; return;
            }
            0x2FAF => {
                g.tick(16); g.push16(0x2FB2); g.pc = 0x4A5E; return;
            }
            0x2FB2 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x2FB6); g.pc = 0x3E7E; return;
            }
            0x2FB6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2FB7 => {
                g.tick(12); g.a = g.read8(0xD499);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x2FBD;
                if g.should_yield() { return; }
                continue;
            }
            0x2FBD => {
                g.tick(12); g.a = g.read8(0xD49A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x2FC2;
                if g.should_yield() { return; }
                continue;
            }
            0x2FC2 => {
                g.tick(12); g.set_hl(0xC972);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x06);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x2FCA;
                if g.should_yield() { return; }
                continue;
            }
            0x2FCA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x0C;
                g.tick(12); g.write8(0xD49A, g.a);
                g.tick(8); g.a = 0x88;
                g.tick(8); g.write8(0xFF01, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF02, g.a);
                g.tick(8); g.a = 0x81;
                g.tick(8); g.write8(0xFF02, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2FDE => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2FE4 => {
                g.tick(8); g.b = 0x03;
                g.tick(12); g.set_hl(0x52ED);
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x2FEA => {
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(8); g.a = 0xF0;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFFB8, g.a);
                g.tick(12); g.write8(0x2000, g.a);
                g.tick(16); g.push16(0x2FF9); g.pc = 0x6635; return;
            }
            0x2FEC => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFFB8, g.a);
                g.tick(12); g.write8(0x2000, g.a);
                g.tick(16); g.push16(0x2FF9); g.pc = 0x6635; return;
            }
            0x2FF9 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.pc = 0x2FFA;
                if g.should_yield() { return; }
            }
            0x2FFA => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.write8(0xFFB8, g.a);
                g.tick(12); g.write8(0x2000, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3001 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.b = 0x03;
                g.tick(12); g.set_hl(0x66A8);
                g.tick(16); g.push16(0x300C); g.pc = 0x3E84; return;
            }
            0x300C => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3010 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x3018); g.pc = 0x3E7E; return;
            }
            0x3018 => {
                g.tick(16); g.push16(0x301B); g.pc = 0x71BF; return;
            }
            0x301B => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x3020); g.pc = 0x3E7E; return;
            }
            0x3020 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3021 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = g.read8(0xFFFE);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x303E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3027;
                if g.should_yield() { return; }
                continue;
            }
            0x3027 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = g.read8(0xFF47);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xDEF1);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x303B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3033;
                if g.should_yield() { return; }
                continue;
            }
            0x3033 => {
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x6524);
                g.tick(16); g.push16(0x303B); g.pc = 0x3E84; return;
            }
            0x303B => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x303C;
                if g.should_yield() { return; }
            }
            0x303C => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.pc = 0x303E;
                if g.should_yield() { return; }
            }
            0x303E => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3040 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = g.read8(0xFFFE);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x305F;
                    return;
                }
                g.tick(8);
                g.pc = 0x3046;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_3046(g: &mut Gb) {
    loop {
        match g.pc {
            0x3046 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = g.read8(0xFF48);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xDEF2);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x305C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3052;
                if g.should_yield() { return; }
                continue;
            }
            0x3052 => {
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x656C);
                g.tick(8); g.c = 0x01;
                g.tick(16); g.push16(0x305C); g.pc = 0x3E84; return;
            }
            0x305C => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.pc = 0x305F;
                if g.should_yield() { return; }
            }
            0x305F => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3061 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = g.read8(0xFFFE);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3080;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3067;
                if g.should_yield() { return; }
                continue;
            }
            0x3067 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = g.read8(0xFF49);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xDEF3);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x307D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3073;
                if g.should_yield() { return; }
                continue;
            }
            0x3073 => {
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x656C);
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x307D); g.pc = 0x3E84; return;
            }
            0x307D => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.pc = 0x3080;
                if g.should_yield() { return; }
            }
            0x3080 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3082 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x3088); g.pc = 0x27C2; return;
            }
            0x3088 => {
                g.tick(8); g.a = 0x08;
                g.tick(16); g.push16(0x308D); g.pc = 0x3E7E; return;
            }
            0x308D => {
                g.tick(16); g.push16(0x3090); g.pc = 0x531E; return;
            }
            0x3090 => {
                g.tick(8); g.a = 0x02;
                g.tick(16); g.push16(0x3095); g.pc = 0x3E7E; return;
            }
            0x3095 => {
                g.tick(16); g.push16(0x3098); g.pc = 0x509D; return;
            }
            0x3098 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x309C); g.pc = 0x3E7E; return;
            }
            0x309C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x309D => {
                g.tick(12); g.a = g.read8(0xCC57);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x30A2;
                if g.should_yield() { return; }
                continue;
            }
            0x30A2 => {
                g.tick(12); g.a = g.read8(0xD735);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x30A8;
                if g.should_yield() { return; }
                continue;
            }
            0x30A8 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8); g.alu_and(0x80);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x30AE => {
                g.tick(12); g.set_hl(0xD735);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(0, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x30E2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x30B7;
                if g.should_yield() { return; }
                continue;
            }
            0x30B7 => {
                g.tick(12); g.a = g.read8(0xCC57);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x30BC;
                if g.should_yield() { return; }
                continue;
            }
            0x30BC => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0x30DC);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCC58);
                g.tick(16); g.push16(0x30D1); g.pc = 0x3E7E; return;
            }
            0x30D1 => {
                g.tick(12); g.a = g.read8(0xCF10);
                g.tick(16); g.push16(0x30D7); g.pc = 0x3D93; return;
            }
            0x30D7 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x30DB); g.pc = 0x3E7E; return;
            }
            0x30DB => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x30E2 => {
                g.tick(8); g.b = 0x06;
                g.tick(12); g.set_hl(0x64EA);
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x30EA => {
                g.tick(8); g.b = 0x06;
                g.tick(12); g.set_hl(0x6527);
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x30F3 => {
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xDA2F, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xDA30, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x30FC => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x3101); g.pc = 0x30F3; return;
            }
            0x3101 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD732);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(4, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xEF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3110;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x310D;
                if g.should_yield() { return; }
                continue;
            }
            0x310D => {
                g.tick(12); g.a = g.read8(0xDA38);
                g.pc = 0x3110;
                if g.should_yield() { return; }
            }
            0x3110 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(16); g.push16(0x3117); g.pc = 0x3D93; return;
            }
            0x3117 => {
                g.tick(12); g.a = g.read8(0xDA38);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x311B => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_de(0xCF5E);
                g.tick(12); g.set_bc(0x0011);
                g.tick(16); g.push16(0x3125); g.pc = 0x00B1; return;
            }
            0x3125 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0xCF6F);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x312F => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.af());
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0xDA2F);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3145;
                    return;
                }
                g.tick(8);
                g.pc = 0x313F;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_313f(g: &mut Gb) {
    loop {
        match g.pc {
            0x313F => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCC55, g.a);
                g.tick(12);
                g.pc = 0x3161;
                if g.should_yield() { return; }
                continue;
            }
            0x3145 => {
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x315E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3149;
                if g.should_yield() { return; }
                continue;
            }
            0x3149 => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x315E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x314D;
                if g.should_yield() { return; }
                continue;
            }
            0x314D => {
                g.tick(8); g.alu_cp(0x06);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x315E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3151;
                if g.should_yield() { return; }
                continue;
            }
            0x3151 => {
                g.tick(8); g.alu_cp(0x08);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x315E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3155;
                if g.should_yield() { return; }
                continue;
            }
            0x3155 => {
                g.tick(8); g.alu_cp(0x0A);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3161;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3159;
                if g.should_yield() { return; }
                continue;
            }
            0x3159 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12);
                g.pc = 0x3161;
                if g.should_yield() { return; }
                continue;
            }
            0x315E => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.pc = 0x3161;
                if g.should_yield() { return; }
            }
            0x3161 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3163 => {
                g.tick(8); g.a = 0x10;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x3168 => {
                g.tick(16); g.push16(0x316B); g.pc = 0x30F3; return;
            }
            0x316B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x316F); g.pc = 0x312F; return;
            }
            0x316F => {
                g.tick(8); g.a = 0x02;
                g.tick(16); g.push16(0x3174); g.pc = 0x312F; return;
            }
            0x3174 => {
                g.tick(12); g.a = g.read8(0xCC55);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x02;
                g.tick(16); g.push16(0x317D); g.pc = 0x3163; return;
            }
            0x317D => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3189;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3181;
                if g.should_yield() { return; }
                continue;
            }
            0x3181 => {
                g.tick(8); g.a = 0x06;
                g.tick(16); g.push16(0x3186); g.pc = 0x312F; return;
            }
            0x3186 => {
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x3189 => {
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x318E); g.pc = 0x312F; return;
            }
            0x318E => {
                g.tick(16); g.push16(0x3191); g.pc = 0x3C36; return;
            }
            0x3191 => {
                g.tick(8); g.a = 0x0A;
                g.tick(16); g.push16(0x3196); g.pc = 0x312F; return;
            }
            0x3196 => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.a = 0x08;
                g.tick(16); g.push16(0x319C); g.pc = 0x312F; return;
            }
            0x319C => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(16); g.push16(0x31A0); g.pc = 0x32F0; return;
            }
            0x31A0 => {
                g.tick(12); g.set_hl(0xD732);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x10; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCD60);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x31AB;
                if g.should_yield() { return; }
                continue;
            }
            0x31AB => {
                g.tick(16); g.push16(0x31AE); g.pc = 0x3306; return;
            }
            0x31AE => {
                g.tick(12); g.set_hl(0xDA38);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(16);
                g.pc = 0x31F9;
                if g.should_yield() { return; }
                continue;
            }
            0x31F9 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(16); g.push16(0x3200); g.pc = 0x3273; return;
            }
            0x3200 => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xDA38);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3211 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCD60);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x325D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x322A;
                if g.should_yield() { return; }
                continue;
            }
            0x322A => {
                g.tick(8); g.a = 0x02;
                g.tick(16); g.push16(0x322F); g.pc = 0x312F; return;
            }
            0x322F => {
                g.tick(12); g.a = g.read8(0xCC55);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x3238); g.pc = 0x3163; return;
            }
            0x3238 => {
                g.tick(12); g.a = g.read8(0xD712);
                g.tick(8); g.alu_cp(0xC8);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3255;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x323F;
                if g.should_yield() { return; }
                continue;
            }
            0x323F => {
                g.tick(12); g.set_hl(0xD5CD);
                g.tick(12); g.set_de(0x0002);
                g.tick(12); g.a = g.read8(0xCF13);
                g.tick(16); g.push16(0x324B); g.pc = 0x3DA7; return;
            }
            0x324B => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x3255); g.pc = 0x3EB4; return;
            }
            0x3255 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(4, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xEF; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x325D;
                if g.should_yield() { return; }
                continue;
            }
            0x325D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.write8(0xFFB3, g.a);
                g.tick(8); g.write8(0xFFB2, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3273 => {
                g.tick(12); g.a = g.read8(0xCD2D);
                g.tick(12); g.write8(0xD058, g.a);
                g.tick(12); g.write8(0xD712, g.a);
                g.tick(8); g.alu_cp(0xC8);
                g.tick(12); g.a = g.read8(0xCD2E);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3287;
                    return;
                }
                g.tick(8);
                g.pc = 0x3283;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_3283(g: &mut Gb) {
    loop {
        match g.pc {
            0x3283 => {
                g.tick(12); g.write8(0xD05C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3287 => {
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x328B => {
                g.tick(12); g.set_hl(0x6745);
                g.tick(12);
                g.pc = 0x329D;
                if g.should_yield() { return; }
                continue;
            }
            0x3290 => {
                g.tick(12); g.set_hl(0x6765);
                g.tick(12);
                g.pc = 0x329D;
                if g.should_yield() { return; }
                continue;
            }
            0x3295 => {
                g.tick(12); g.set_hl(0x6789);
                g.tick(12);
                g.pc = 0x329D;
                if g.should_yield() { return; }
                continue;
            }
            0x329A => {
                g.tick(12); g.set_hl(0x67A9);
                g.pc = 0x329D;
                if g.should_yield() { return; }
            }
            0x329D => {
                g.tick(8); g.b = 0x15;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x32F0 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(12); g.write8(0xD091, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD08B, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD08C, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xD08D, g.a);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12); g.write8(0xD08E, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3306 => {
                g.tick(12); g.set_hl(0xD503);
                g.tick(8); g.d = 0x00;
                g.tick(12); g.a = g.read8(0xCF13);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCD2D, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.pc = 0x3317;
                if g.should_yield() { return; }
            }
            0x3317 => {
                g.tick(12); g.write8(0xCD2E, g.a);
                g.tick(16);
                g.pc = 0x3379;
                if g.should_yield() { return; }
                continue;
            }
            0x331D => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x3327;
                if g.should_yield() { return; }
                continue;
            }
            0x3327 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD091);
                g.tick(8); g.write8(0xFFB8, g.a);
                g.tick(12); g.write8(0x2000, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.b = 0x09;
                g.tick(12); g.set_hl(0x7DFF);
                g.tick(16); g.push16(0x333B); g.pc = 0x3E84; return;
            }
            0x333B => {
                g.tick(12); g.set_hl(0x336B);
                g.tick(16); g.push16(0x3341); g.pc = 0x3C36; return;
            }
            0x3341 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFB8, g.a);
                g.tick(12); g.write8(0x2000, g.a);
                g.tick(8); g.b = 0x3A;
                g.tick(12); g.set_hl(0x6A02);
                g.tick(16); g.push16(0x3350); g.pc = 0x3E84; return;
            }
            0x3350 => {
                g.tick(16);
                g.pc = 0x373E;
                return;
            }
            0x3353 => {
                g.tick(12); g.a = g.read8(0xCF0B);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3362;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3359;
                if g.should_yield() { return; }
                continue;
            }
            0x3359 => {
                g.tick(12); g.a = g.read8(0xD08B);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.a = g.read8(0xD08C);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3362 => {
                g.tick(12); g.a = g.read8(0xD08D);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.a = g.read8(0xD08E);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x336B => {
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4);
                g.tick(8); g.h = 0x08;
                g.pc = 0x3370;
                if g.should_yield() { return; }
            }
            0x3370 => {
                g.tick(16); g.push16(0x3373); g.pc = 0x3353; return;
            }
            0x3373 => {
                g.tick(16); g.push16(0x3376); g.pc = 0x1919; return;
            }
            0x3376 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x3379 => {
                g.tick(12); g.a = g.read8(0xCD2D);
                g.tick(8); g.alu_cp(0xE1);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x337F;
                if g.should_yield() { return; }
                continue;
            }
            0x337F => {
                g.tick(8); g.alu_cp(0xF2);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x3382;
                if g.should_yield() { return; }
                continue;
            }
            0x3382 => {
                g.tick(8); g.alu_cp(0xF3);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x3385;
                if g.should_yield() { return; }
                continue;
            }
            0x3385 => {
                g.tick(12); g.a = g.read8(0xD05B);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x338A;
                if g.should_yield() { return; }
                continue;
            }
            0x338A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFC6, g.a);
                g.tick(16); g.push16(0x3391); g.pc = 0x2233; return;
            }
            0x3391 => {
                g.tick(8); g.a = 0x1F;
                g.tick(12); g.write8(0xC0EF, g.a);
                g.tick(12); g.write8(0xC0F0, g.a);
                g.tick(12); g.a = g.read8(0xCD2D);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0x33C8);
                g.pc = 0x33A0;
                if g.should_yield() { return; }
            }
            0x33A0 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x33AC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x33A5;
                if g.should_yield() { return; }
                continue;
            }
            0x33A5 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x33A0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x33A8;
                if g.should_yield() { return; }
                continue;
            }
            0x33A8 => {
                g.tick(8); g.a = 0xF5;
                g.tick(12);
                g.pc = 0x33BD;
                return;
            }
            0x33AC => {
                g.tick(12); g.set_hl(0x33C3);
                g.pc = 0x33AF;
                if g.should_yield() { return; }
            }
            0x33AF => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x33BB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x33B4;
                if g.should_yield() { return; }
                continue;
            }
            0x33B4 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x33AF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x33B7;
                if g.should_yield() { return; }
                continue;
            }
            0x33B7 => {
                g.tick(8); g.a = 0xF8;
                g.tick(12);
                g.pc = 0x33BD;
                return;
            }
            0x33BB => {
                g.tick(8); g.a = 0xFB;
                g.pc = 0x33BD;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_33bd(g: &mut Gb) {
    loop {
        match g.pc {
            0x33BD => {
                g.tick(12); g.write8(0xC0EE, g.a);
                g.tick(16);
                g.pc = 0x2238;
                return;
            }
            0x33EF => {
                g.tick(16); g.push16(0x33F2); g.pc = 0x36EC; return;
            }
            0x33F2 => {
                g.tick(8); g.b = 0x01;
                g.tick(12); g.set_hl(0x778E);
                g.tick(12);
                g.pc = 0x3408;
                if g.should_yield() { return; }
                continue;
            }
            0x33F9 => {
                g.tick(16); g.push16(0x33FC); g.pc = 0x36EC; return;
            }
            0x33FC => {
                g.tick(8); g.b = 0x08;
                g.tick(12); g.set_hl(0x546F);
                g.tick(12);
                g.pc = 0x3408;
                if g.should_yield() { return; }
                continue;
            }
            0x3403 => {
                g.tick(8); g.b = 0x14;
                g.tick(12); g.set_hl(0x667D);
                g.pc = 0x3408;
                if g.should_yield() { return; }
            }
            0x3408 => {
                g.tick(16); g.push16(0x340B); g.pc = 0x3E84; return;
            }
            0x340B => {
                g.tick(16);
                g.pc = 0x28CF;
                return;
            }
            0x340E => {
                g.tick(8); g.b = 0x05;
                g.tick(12); g.set_hl(0x7CB0);
                g.tick(12);
                g.pc = 0x3408;
                if g.should_yield() { return; }
                continue;
            }
            0x3415 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD3B, g.a);
                g.tick(12); g.write8(0xC206, g.a);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.pc = 0x3421;
                if g.should_yield() { return; }
            }
            0x3421 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3422 => {
                g.tick(8); g.a = 0x1C;
                g.tick(16); g.push16(0x3427); g.pc = 0x3EB4; return;
            }
            0x3427 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x342A => {
                g.tick(12); g.a = g.read8(0xD471);
                g.tick(8); g.alu_and(0x3F);
                g.tick(12); g.write8(0xD471, g.a);
                g.tick(12); g.set_hl(0xD16A);
                g.tick(8); g.c = 0x06;
                g.tick(8); g.b = 0x39;
                g.pc = 0x3439;
                if g.should_yield() { return; }
            }
            0x3439 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x54);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x345C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x343E;
                if g.should_yield() { return; }
                continue;
            }
            0x343E => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_de(0x0008);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3453;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3447;
                if g.should_yield() { return; }
                continue;
            }
            0x3447 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3453;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x344B;
                if g.should_yield() { return; }
                continue;
            }
            0x344B => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3453;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x344F;
                if g.should_yield() { return; }
                continue;
            }
            0x344F => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x345B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3453;
                if g.should_yield() { return; }
                continue;
            }
            0x3453 => {
                g.tick(12); g.a = g.read8(0xD471);
                g.tick(8);
                g.a = g.a | 0x40;
                g.tick(12); g.write8(0xD471, g.a);
                g.pc = 0x345B;
                if g.should_yield() { return; }
            }
            0x345B => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x345C;
                if g.should_yield() { return; }
            }
            0x345C => {
                g.tick(12); g.set_de(0x002C);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3439;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3463;
                if g.should_yield() { return; }
                continue;
            }
            0x3463 => {
                g.tick(16); g.push16(0x3466); g.pc = 0x3467; return;
            }
            0x3466 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3467 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.pc = 0x3469;
                if g.should_yield() { return; }
            }
            0x3469 => {
                g.tick(12); g.set_hl(0x4DB8);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x3471); g.pc = 0x3E84; return;
            }
            0x3471 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x3474;
                if g.should_yield() { return; }
                continue;
            }
            0x3474 => {
                g.tick(12); g.a = g.read8(0xD471);
                g.tick(8);
                g.a = g.a | 0x80;
                g.tick(12); g.write8(0xD471, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x347D => {
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.b = 0x01;
                g.tick(12); g.set_hl(0x7ABF);
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x3488 => {
                g.tick(16); g.push16(0x348B); g.pc = 0x3490; return;
            }
            0x348B => {
                g.tick(8); g.c = 0x06;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x3490 => {
                g.tick(8); g.a = 0x09;
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(16); g.push16(0x3497); g.pc = 0x34F9; return;
            }
            0x3497 => {
                g.tick(8); g.a = g.read8(0xFF8D);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x34A1 => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_add(0x0E);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.h = 0xC2;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(8);
                let v_r = g.cb_swap(g.c); g.c = v_r;
                g.tick(8); g.a = g.read8(0xFF8D);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_add(0x02);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x34BC => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x34C4;
                if g.should_yield() { return; }
            }
            0x34C4 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.pc = 0x34C8;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

