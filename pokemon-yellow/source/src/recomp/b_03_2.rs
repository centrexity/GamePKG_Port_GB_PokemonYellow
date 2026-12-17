// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x03 (part 2).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_03_5e1a(g: &mut Gb) {
    loop {
        match g.pc {
            0x5E1A => {
                g.tick(16); g.push16(0x5E1D); g.pc = 0x6842; return;
            }
            0x5E1D => {
                g.tick(8); g.c = 0x1E;
                g.tick(16); g.push16(0x5E22); g.pc = 0x372F; return;
            }
            0x5E22 => {
                g.tick(16);
                g.pc = 0x64A5;
                return;
            }
            0x5E25 => {
                g.tick(16);
                g.pc = 0x64B5;
                return;
            }
            0x5E2E => {
                g.tick(8); g.b = 0x64;
                g.pc = 0x5E30;
                if g.should_yield() { return; }
            }
            0x5E30 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x64B5;
                    return;
                }
                g.tick(12);
                g.pc = 0x5E37;
                if g.should_yield() { return; }
                continue;
            }
            0x5E37 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xD0DA, g.a);
                g.tick(16);
                g.pc = 0x6497;
                return;
            }
            0x5E3E => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x64B5;
                    return;
                }
                g.tick(12);
                g.pc = 0x5E45;
                if g.should_yield() { return; }
                continue;
            }
            0x5E45 => {
                g.tick(12); g.set_hl(0xD062);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x430A);
                g.tick(8); g.b = 0x3D;
                g.tick(8); g.d = 0x03;
                g.tick(16); g.push16(0x5E54); g.pc = 0x3E84; return;
            }
            0x5E54 => {
                g.tick(16);
                g.pc = 0x6497;
                return;
            }
            0x5E57 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD71E, g.a);
                g.tick(16); g.push16(0x5E5E); g.pc = 0x42D1; return;
            }
            0x5E5E => {
                g.tick(12); g.a = g.read8(0x42D1);
                g.tick(8); g.alu_cp(0x18);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E6A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E65;
                if g.should_yield() { return; }
                continue;
            }
            0x5E65 => {
                g.tick(12); g.set_hl(0x5EA7);
                g.tick(12);
                g.pc = 0x5E7B;
                if g.should_yield() { return; }
                continue;
            }
            0x5E6A => {
                g.tick(8); g.alu_cp(0x24);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E73;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E6E;
                if g.should_yield() { return; }
                continue;
            }
            0x5E6E => {
                g.tick(12); g.set_hl(0x5ED0);
                g.tick(12);
                g.pc = 0x5E7B;
                if g.should_yield() { return; }
                continue;
            }
            0x5E73 => {
                g.tick(8); g.alu_cp(0x5E);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x64B5;
                    return;
                }
                g.tick(12);
                g.pc = 0x5E78;
                if g.should_yield() { return; }
                continue;
            }
            0x5E78 => {
                g.tick(12); g.set_hl(0x5EF9);
                g.pc = 0x5E7B;
                if g.should_yield() { return; }
            }
            0x5E7B => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x5E7F;
                if g.should_yield() { return; }
            }
            0x5E7F => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x64B5;
                    return;
                }
                g.tick(12);
                g.pc = 0x5E85;
                if g.should_yield() { return; }
                continue;
            }
            0x5E85 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E96;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E88;
                if g.should_yield() { return; }
                continue;
            }
            0x5E88 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E97;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E8C;
                if g.should_yield() { return; }
                continue;
            }
            0x5E8C => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E98;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E90;
                if g.should_yield() { return; }
                continue;
            }
            0x5E90 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD71E, g.a);
                g.tick(12);
                g.pc = 0x5E9B;
                if g.should_yield() { return; }
                continue;
            }
            0x5E96 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x5E97;
                if g.should_yield() { return; }
            }
            0x5E97 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x5E98;
                if g.should_yield() { return; }
            }
            0x5E98 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x5E7F;
                if g.should_yield() { return; }
                continue;
            }
            0x5E9B => {
                g.tick(12); g.set_hl(0x652C);
                g.tick(16); g.push16(0x5EA1); g.pc = 0x3C36; return;
            }
            0x5EA1 => {
                g.tick(12); g.set_hl(0xD727);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F02 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x64B5;
                    return;
                }
                g.tick(12);
                g.pc = 0x5F09;
                if g.should_yield() { return; }
                continue;
            }
            0x5F09 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD077, g.a);
                g.tick(16);
                g.pc = 0x6497;
                return;
            }
            0x5F11 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x64B5;
                    return;
                }
                g.tick(12);
                g.pc = 0x5F18;
                if g.should_yield() { return; }
                continue;
            }
            0x5F18 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0x430A);
                g.tick(8); g.b = 0x3D;
                g.tick(8); g.d = 0x03;
                g.tick(16); g.push16(0x5F2C); g.pc = 0x3E84; return;
            }
            0x5F2C => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0xD062);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x6497;
                return;
            }
            0x5F38 => {
                g.tick(8); g.b = 0xC8;
                g.tick(16);
                g.pc = 0x5E30;
                if g.should_yield() { return; }
                continue;
            }
            0x5F3D => {
                g.tick(8); g.b = 0xFA;
                g.tick(16);
                g.pc = 0x5E30;
                if g.should_yield() { return; }
                continue;
            }
            0x5F42 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x64B5;
                    return;
                }
                g.tick(12);
                g.pc = 0x5F49;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_5f49(g: &mut Gb) {
    loop {
        match g.pc {
            0x5F49 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0x430A);
                g.tick(8); g.b = 0x3D;
                g.tick(8); g.d = 0x03;
                g.tick(16); g.push16(0x5F5D); g.pc = 0x3E84; return;
            }
            0x5F5D => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0xD062);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x6497;
                return;
            }
            0x5F69 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5F78;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F6F;
                if g.should_yield() { return; }
                continue;
            }
            0x5F6F => {
                g.tick(16); g.push16(0x5F72); g.pc = 0x64B5; return;
            }
            0x5F72 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F78 => {
                g.tick(12); g.set_hl(0xCFD1);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_sub(0x37);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5F89); g.pc = 0x6497; return;
            }
            0x5F89 => {
                g.tick(8); g.a = 0xAE;
                g.tick(12); g.write8(0xCFD1, g.a);
                g.tick(16); g.push16(0x5F91); g.pc = 0x371B; return;
            }
            0x5F91 => {
                g.tick(16); g.push16(0x5F94); g.pc = 0x3DDB; return;
            }
            0x5F94 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(8); g.b = 0x0F;
                g.tick(12); g.set_hl(0x73DE);
                g.tick(16); g.push16(0x5F9F); g.pc = 0x3E84; return;
            }
            0x5F9F => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0x430A);
                g.tick(8); g.b = 0x3D;
                g.tick(8); g.d = 0x03;
                g.tick(16); g.push16(0x5FB3); g.pc = 0x3E84; return;
            }
            0x5FB3 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5FBD => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6034;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FC3;
                if g.should_yield() { return; }
                continue;
            }
            0x5FC3 => {
                g.tick(16); g.push16(0x5FC6); g.pc = 0x6842; return;
            }
            0x5FC6 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x17);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FE8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FCD;
                if g.should_yield() { return; }
                continue;
            }
            0x5FCD => {
                g.tick(12); g.a = g.read8(0xD7D7);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x602E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FD4;
                if g.should_yield() { return; }
                continue;
            }
            0x5FD4 => {
                g.tick(12); g.set_hl(0x60AC);
                g.tick(16); g.push16(0x5FDA); g.pc = 0x34BC; return;
            }
            0x5FDA => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x602E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FDC;
                if g.should_yield() { return; }
                continue;
            }
            0x5FDC => {
                g.tick(12); g.set_hl(0x60C4);
                g.tick(16); g.push16(0x5FE2); g.pc = 0x3C36; return;
            }
            0x5FE2 => {
                g.tick(12); g.set_hl(0xD7D7);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5FE8 => {
                g.tick(8); g.alu_cp(0x1B);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6007;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FEC;
                if g.should_yield() { return; }
                continue;
            }
            0x5FEC => {
                g.tick(12); g.a = g.read8(0xD7DF);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x602E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FF3;
                if g.should_yield() { return; }
                continue;
            }
            0x5FF3 => {
                g.tick(12); g.set_hl(0x60B5);
                g.tick(16); g.push16(0x5FF9); g.pc = 0x34BC; return;
            }
            0x5FF9 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x602E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FFB;
                if g.should_yield() { return; }
                continue;
            }
            0x5FFB => {
                g.tick(12); g.set_hl(0x60C4);
                g.tick(16); g.push16(0x6001); g.pc = 0x3C36; return;
            }
            0x6001 => {
                g.tick(12); g.set_hl(0xD7DF);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6007 => {
                g.tick(8); g.alu_cp(0x3A);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x602E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x600B;
                if g.should_yield() { return; }
                continue;
            }
            0x600B => {
                g.tick(16); g.push16(0x600E); g.pc = 0x154A; return;
            }
            0x600E => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x602E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6010;
                if g.should_yield() { return; }
                continue;
            }
            0x6010 => {
                g.tick(12); g.set_hl(0x4B01);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x6018); g.pc = 0x3E84; return;
            }
            0x6018 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x602E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x601A;
                if g.should_yield() { return; }
                continue;
            }
            0x601A => {
                g.tick(12); g.set_hl(0x60C4);
                g.tick(16); g.push16(0x6020); g.pc = 0x3C36; return;
            }
            0x6020 => {
                g.tick(16); g.push16(0x6023); g.pc = 0x6842; return;
            }
            0x6023 => {
                g.tick(8); g.e = 0x1A;
                g.tick(12); g.set_hl(0x5001);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x602D); g.pc = 0x3E84; return;
            }
            0x602D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x602E => {
                g.tick(12); g.set_hl(0x60BA);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x6034 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(8); g.b = 0xF8;
                g.tick(12); g.set_hl(0xD16E);
                g.tick(16); g.push16(0x6040); g.pc = 0x6094; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_6040(g: &mut Gb) {
    loop {
        match g.pc {
            0x6040 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x604C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6046;
                if g.should_yield() { return; }
                continue;
            }
            0x6046 => {
                g.tick(12); g.set_hl(0xD8A7);
                g.tick(16); g.push16(0x604C); g.pc = 0x6094; return;
            }
            0x604C => {
                g.tick(12); g.set_hl(0xD017);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCFE8);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_and(0x07);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6063;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x605E;
                if g.should_yield() { return; }
                continue;
            }
            0x605E => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.pc = 0x6063;
                if g.should_yield() { return; }
            }
            0x6063 => {
                g.tick(16); g.push16(0x6066); g.pc = 0x36F8; return;
            }
            0x6066 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0x60BA);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x3C36;
                    return;
                }
                g.tick(12);
                g.pc = 0x6070;
                if g.should_yield() { return; }
                continue;
            }
            0x6070 => {
                g.tick(12); g.set_hl(0x60C4);
                g.tick(16); g.push16(0x6076); g.pc = 0x3C36; return;
            }
            0x6076 => {
                g.tick(12); g.a = g.read8(0xD082);
                g.tick(8); g.alu_and(0x80);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x608E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x607D;
                if g.should_yield() { return; }
                continue;
            }
            0x607D => {
                g.tick(16); g.push16(0x6080); g.pc = 0x373E; return;
            }
            0x6080 => {
                g.tick(8); g.b = 0x08;
                g.tick(12); g.set_hl(0x59CF);
                g.tick(16); g.push16(0x6088); g.pc = 0x3E84; return;
            }
            0x6088 => {
                g.tick(12); g.a = g.read8(0xC02C);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6088;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x608E;
                if g.should_yield() { return; }
                continue;
            }
            0x608E => {
                g.tick(12); g.set_hl(0x60BF);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x6094 => {
                g.tick(12); g.set_de(0x002C);
                g.tick(8); g.c = 0x06;
                g.pc = 0x6099;
                if g.should_yield() { return; }
            }
            0x6099 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8); g.alu_and(0x07);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60A4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x609F;
                if g.should_yield() { return; }
                continue;
            }
            0x609F => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.pc = 0x60A4;
                if g.should_yield() { return; }
            }
            0x60A4 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6099;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60AB;
                if g.should_yield() { return; }
                continue;
            }
            0x60AB => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x60C4 => {
                g.tick(4); g.op_rla();
                g.tick(12); g.write8(0x2D6B, g.a);
                g.tick(8); g.b = 0x08;
                g.pc = 0x60CA;
                if g.should_yield() { return; }
            }
            0x60CA => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60E4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60D0;
                if g.should_yield() { return; }
                continue;
            }
            0x60D0 => {
                g.tick(16); g.push16(0x60D3); g.pc = 0x2233; return;
            }
            0x60D3 => {
                g.tick(8); g.a = 0xB8;
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x60DA); g.pc = 0x2211; return;
            }
            0x60DA => {
                g.tick(12); g.a = g.read8(0xC028);
                g.tick(8); g.alu_cp(0xB8);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60DA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60E1;
                if g.should_yield() { return; }
                continue;
            }
            0x60E1 => {
                g.tick(16); g.push16(0x60E4); g.pc = 0x216B; return;
            }
            0x60E4 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x60E7 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x64B5;
                    return;
                }
                g.tick(12);
                g.pc = 0x60EE;
                if g.should_yield() { return; }
                continue;
            }
            0x60EE => {
                g.tick(12); g.set_hl(0x60F4);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x60F9 => {
                g.tick(16); g.push16(0x60FC); g.pc = 0x6182; return;
            }
            0x60FC => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x64B5;
                    return;
                }
                g.tick(12);
                g.pc = 0x60FF;
                if g.should_yield() { return; }
                continue;
            }
            0x60FF => {
                g.tick(12); g.set_bc(0x0585);
                g.tick(8); g.a = 0x01;
                g.tick(12);
                g.pc = 0x615B;
                return;
            }
            0x6106 => {
                g.tick(16); g.push16(0x6109); g.pc = 0x6182; return;
            }
            0x6109 => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x64B5;
                    return;
                }
                g.tick(12);
                g.pc = 0x610C;
                if g.should_yield() { return; }
                continue;
            }
            0x610C => {
                g.tick(16); g.push16(0x610F); g.pc = 0x3E6D; return;
            }
            0x610F => {
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6125;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6113;
                if g.should_yield() { return; }
                continue;
            }
            0x6113 => {
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x610C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6119;
                if g.should_yield() { return; }
                continue;
            }
            0x6119 => {
                g.tick(12); g.set_hl(0x612C);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.pc = 0x6125;
                if g.should_yield() { return; }
            }
            0x6125 => {
                g.tick(8); g.a = 0x00;
                g.tick(4); g.op_rla();
                g.tick(8); g.alu_xor(0x01);
                g.tick(12);
                g.pc = 0x615B;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_6130(g: &mut Gb) {
    loop {
        match g.pc {
            0x6130 => {
                g.tick(16); g.push16(0x6133); g.pc = 0x6182; return;
            }
            0x6133 => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x64B5;
                    return;
                }
                g.tick(12);
                g.pc = 0x6136;
                if g.should_yield() { return; }
                continue;
            }
            0x6136 => {
                g.tick(12); g.set_hl(0x5EA4);
                g.tick(8); g.b = 0x3D;
                g.tick(16); g.push16(0x613E); g.pc = 0x3E84; return;
            }
            0x613E => {
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x616E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6149;
                if g.should_yield() { return; }
                continue;
            }
            0x6149 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(16); g.push16(0x6151); g.pc = 0x3E6D; return;
            }
            0x6151 => {
                g.tick(8); g.alu_and(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x615B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6155;
                if g.should_yield() { return; }
                continue;
            }
            0x6155 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(12);
                g.pc = 0x616E;
                if g.should_yield() { return; }
                continue;
            }
            0x615B => {
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x616E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6161;
                if g.should_yield() { return; }
                continue;
            }
            0x6161 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD05E, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xD058, g.a);
                g.pc = 0x616E;
                if g.should_yield() { return; }
            }
            0x616E => {
                g.tick(12); g.set_hl(0xD6FF);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x4816);
                g.tick(16); g.push16(0x617E); g.pc = 0x3E84; return;
            }
            0x617E => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6182 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x618A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6188;
                if g.should_yield() { return; }
                continue;
            }
            0x6188 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x618A => {
                g.tick(16); g.push16(0x618D); g.pc = 0x6808; return;
            }
            0x618D => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x61B5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x618F;
                if g.should_yield() { return; }
                continue;
            }
            0x618F => {
                g.tick(12); g.a = g.read8(0xD6FF);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x61B5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6196;
                if g.should_yield() { return; }
                continue;
            }
            0x6196 => {
                g.tick(16); g.push16(0x6199); g.pc = 0x6842; return;
            }
            0x6199 => {
                g.tick(12); g.set_hl(0x652C);
                g.tick(16); g.push16(0x619F); g.pc = 0x3C36; return;
            }
            0x619F => {
                g.tick(8); g.a = 0x8E;
                g.tick(16); g.push16(0x61A4); g.pc = 0x2238; return;
            }
            0x61A4 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD49B, g.a);
                g.tick(8); g.a = 0x81;
                g.tick(12); g.write8(0xD470, g.a);
                g.tick(8); g.c = 0x50;
                g.tick(16); g.push16(0x61B3); g.pc = 0x372F; return;
            }
            0x61B3 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x61B5 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x61B7 => {
                g.tick(16);
                g.pc = 0x64BA;
                return;
            }
            0x61BA => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x64B5;
                    return;
                }
                g.tick(12);
                g.pc = 0x61C1;
                if g.should_yield() { return; }
                continue;
            }
            0x61C1 => {
                g.tick(16); g.push16(0x61C4); g.pc = 0x6842; return;
            }
            0x61C4 => {
                g.tick(8); g.b = 0x1D;
                g.tick(12); g.set_hl(0x405C);
                g.tick(16); g.push16(0x61CC); g.pc = 0x3E84; return;
            }
            0x61CC => {
                g.tick(12); g.set_hl(0x61EB);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x61E3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x61D1;
                if g.should_yield() { return; }
                continue;
            }
            0x61D1 => {
                g.tick(8); g.c = 0x04;
                g.pc = 0x61D3;
                if g.should_yield() { return; }
            }
            0x61D3 => {
                g.tick(8); g.a = 0x9E;
                g.tick(16); g.push16(0x61D8); g.pc = 0x3736; return;
            }
            0x61D8 => {
                g.tick(8); g.a = 0xB2;
                g.tick(16); g.push16(0x61DD); g.pc = 0x3736; return;
            }
            0x61DD => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x61D3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x61E0;
                if g.should_yield() { return; }
                continue;
            }
            0x61E0 => {
                g.tick(12); g.set_hl(0x61E6);
                g.pc = 0x61E3;
                if g.should_yield() { return; }
            }
            0x61E3 => {
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x61F0 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x64B5;
                    return;
                }
                g.tick(12);
                g.pc = 0x61F7;
                if g.should_yield() { return; }
                continue;
            }
            0x61F7 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.pc = 0x6201;
                if g.should_yield() { return; }
            }
            0x6201 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(16); g.push16(0x620D); g.pc = 0x11C8; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_620d(g: &mut Gb) {
    loop {
        match g.pc {
            0x620D => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6212;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x620F;
                if g.should_yield() { return; }
                continue;
            }
            0x620F => {
                g.tick(16);
                g.pc = 0x634C;
                return;
            }
            0x6212 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x622F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6218;
                if g.should_yield() { return; }
                continue;
            }
            0x6218 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x622F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6222;
                if g.should_yield() { return; }
                continue;
            }
            0x6222 => {
                g.tick(12); g.a = g.read8(0xD063);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x622F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6229;
                if g.should_yield() { return; }
                continue;
            }
            0x6229 => {
                g.tick(16); g.push16(0x622C); g.pc = 0x64B5; return;
            }
            0x622C => {
                g.tick(16);
                g.pc = 0x634C;
                return;
            }
            0x622F => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x52);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x6316;
                    return;
                }
                g.tick(12);
                g.pc = 0x6237;
                if g.should_yield() { return; }
                continue;
            }
            0x6237 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCCDB, g.a);
                g.tick(12); g.set_hl(0x6358);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x50);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6249;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6246;
                if g.should_yield() { return; }
                continue;
            }
            0x6246 => {
                g.tick(12); g.set_hl(0x635D);
                g.pc = 0x6249;
                if g.should_yield() { return; }
            }
            0x6249 => {
                g.tick(16); g.push16(0x624C); g.pc = 0x3C36; return;
            }
            0x624C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC2E, g.a);
                g.tick(12); g.set_hl(0x5320);
                g.tick(8); g.b = 0x0F;
                g.tick(16); g.push16(0x6258); g.pc = 0x3E84; return;
            }
            0x6258 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xCC2E, g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6201;
                    return;
                }
                g.tick(8);
                g.pc = 0x625F;
                if g.should_yield() { return; }
                continue;
            }
            0x625F => {
                g.tick(12); g.set_hl(0xD172);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x6268); g.pc = 0x6627; return;
            }
            0x6268 => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x6270); g.pc = 0x2F4D; return;
            }
            0x6270 => {
                g.tick(16); g.push16(0x6273); g.pc = 0x3813; return;
            }
            0x6273 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x50);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x62D9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x627B;
                if g.should_yield() { return; }
                continue;
            }
            0x627B => {
                g.tick(12); g.set_bc(0x0015);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xC0);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x628C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6284;
                if g.should_yield() { return; }
                continue;
            }
            0x6284 => {
                g.tick(12); g.set_hl(0x6362);
                g.tick(16); g.push16(0x628A); g.pc = 0x3C36; return;
            }
            0x628A => {
                g.tick(12);
                g.pc = 0x6212;
                if g.should_yield() { return; }
                continue;
            }
            0x628C => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_add(0x40);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x6298); g.pc = 0x654A; return;
            }
            0x6298 => {
                g.tick(8); g.a = 0x8E;
                g.tick(16); g.push16(0x629D); g.pc = 0x2238; return;
            }
            0x629D => {
                g.tick(12); g.set_hl(0x6367);
                g.tick(16); g.push16(0x62A3); g.pc = 0x3C36; return;
            }
            0x62A3 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(16); g.push16(0x62AA); g.pc = 0x3DF2; return;
            }
            0x62AA => {
                g.tick(16); g.push16(0x62AD); g.pc = 0x3E03; return;
            }
            0x62AD => {
                g.tick(16);
                g.pc = 0x64A5;
                return;
            }
            0x62B0 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x62CC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x62BA;
                if g.should_yield() { return; }
                continue;
            }
            0x62BA => {
                g.tick(12); g.set_hl(0xD187);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x62C3); g.pc = 0x3A74; return;
            }
            0x62C3 => {
                g.tick(12); g.set_de(0xD02C);
                g.tick(12); g.set_bc(0x0004);
                g.tick(16); g.push16(0x62CC); g.pc = 0x00B1; return;
            }
            0x62CC => {
                g.tick(8); g.a = 0x8E;
                g.tick(16); g.push16(0x62D1); g.pc = 0x2238; return;
            }
            0x62D1 => {
                g.tick(12); g.set_hl(0x636C);
                g.tick(16); g.push16(0x62D7); g.pc = 0x3C36; return;
            }
            0x62D7 => {
                g.tick(12);
                g.pc = 0x62A3;
                if g.should_yield() { return; }
                continue;
            }
            0x62D9 => {
                g.tick(16); g.push16(0x62DC); g.pc = 0x62E1; return;
            }
            0x62DC => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x62B0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x62DE;
                if g.should_yield() { return; }
                continue;
            }
            0x62DE => {
                g.tick(16);
                g.pc = 0x6349;
                return;
            }
            0x62E1 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(16); g.push16(0x62E8); g.pc = 0x65BB; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_62e8(g: &mut Gb) {
    loop {
        match g.pc {
            0x62E8 => {
                g.tick(12); g.set_hl(0xD172);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x62F1); g.pc = 0x6627; return;
            }
            0x62F1 => {
                g.tick(12); g.set_bc(0x0015);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x51);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6311;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6300;
                if g.should_yield() { return; }
                continue;
            }
            0x6300 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x3F);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6305;
                if g.should_yield() { return; }
                continue;
            }
            0x6305 => {
                g.tick(8); g.alu_add(0x0A);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x630B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x630A;
                if g.should_yield() { return; }
                continue;
            }
            0x630A => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x630B;
                if g.should_yield() { return; }
            }
            0x630B => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0xC0);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6311 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6314;
                if g.should_yield() { return; }
                continue;
            }
            0x6314 => {
                g.tick(12);
                g.pc = 0x630B;
                if g.should_yield() { return; }
                continue;
            }
            0x6316 => {
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xCC26);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.b = 0x04;
                g.pc = 0x6323;
                if g.should_yield() { return; }
            }
            0x6323 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xD172);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x632D); g.pc = 0x6627; return;
            }
            0x632D => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x633A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6331;
                if g.should_yield() { return; }
                continue;
            }
            0x6331 => {
                g.tick(16); g.push16(0x6334); g.pc = 0x62E1; return;
            }
            0x6334 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x633A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6336;
                if g.should_yield() { return; }
                continue;
            }
            0x6336 => {
                g.tick(12); g.set_hl(0xCC27);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.pc = 0x633A;
                if g.should_yield() { return; }
            }
            0x633A => {
                g.tick(12); g.set_hl(0xCC26);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6323;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6342;
                if g.should_yield() { return; }
                continue;
            }
            0x6342 => {
                g.tick(12); g.a = g.read8(0xCC27);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x62B0;
                    return;
                }
                g.tick(12);
                g.pc = 0x6349;
                if g.should_yield() { return; }
                continue;
            }
            0x6349 => {
                g.tick(16); g.push16(0x634C); g.pc = 0x64B0; return;
            }
            0x634C => {
                g.tick(16); g.push16(0x634F); g.pc = 0x3DF2; return;
            }
            0x634F => {
                g.tick(16); g.push16(0x6352); g.pc = 0x3E03; return;
            }
            0x6352 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6371 => {
                g.tick(16);
                g.pc = 0x64B5;
                return;
            }
            0x6374 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x64B5;
                    return;
                }
                g.tick(12);
                g.pc = 0x637B;
                if g.should_yield() { return; }
                continue;
            }
            0x637B => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_sub(0xC9);
                g.tick(8); g.push16(g.af());
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6385;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6383;
                if g.should_yield() { return; }
                continue;
            }
            0x6383 => {
                g.tick(8); g.alu_add(0x37);
                g.pc = 0x6385;
                if g.should_yield() { return; }
            }
            0x6385 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.a = 0x44;
                g.tick(16); g.push16(0x638E); g.pc = 0x3EB4; return;
            }
            0x638E => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(12); g.write8(0xD0DF, g.a);
                g.tick(16); g.push16(0x6397); g.pc = 0x2F4D; return;
            }
            0x6397 => {
                g.tick(16); g.push16(0x639A); g.pc = 0x3813; return;
            }
            0x639A => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.set_hl(0x6483);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x63A3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x63A0;
                if g.should_yield() { return; }
                continue;
            }
            0x63A0 => {
                g.tick(12); g.set_hl(0x6488);
                g.pc = 0x63A3;
                if g.should_yield() { return; }
            }
            0x63A3 => {
                g.tick(16); g.push16(0x63A6); g.pc = 0x3C36; return;
            }
            0x63A6 => {
                g.tick(12); g.set_hl(0x648D);
                g.tick(16); g.push16(0x63AC); g.pc = 0x3C36; return;
            }
            0x63AC => {
                g.tick(12); g.set_hl(0xC43A);
                g.tick(12); g.set_bc(0x080F);
                g.tick(8); g.a = 0x14;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x63BA); g.pc = 0x3010; return;
            }
            0x63BA => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x63C6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x63C0;
                if g.should_yield() { return; }
                continue;
            }
            0x63C0 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x63C6 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.push16(g.af());
                g.pc = 0x63CE;
                if g.should_yield() { return; }
            }
            0x63CE => {
                g.tick(12); g.set_hl(0xCF4A);
                g.tick(12); g.set_de(0xD035);
                g.tick(12); g.set_bc(0x000E);
                g.tick(16); g.push16(0x63DA); g.pc = 0x00B1; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_63da(g: &mut Gb) {
    loop {
        match g.pc {
            0x63DA => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(16); g.push16(0x63E7); g.pc = 0x11C8; return;
            }
            0x63E7 => {
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_hl(0xD035);
                g.tick(12); g.set_de(0xCF4A);
                g.tick(12); g.set_bc(0x000E);
                g.tick(16); g.push16(0x63F4); g.pc = 0x00B1; return;
            }
            0x63F4 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6405;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x63F7;
                if g.should_yield() { return; }
                continue;
            }
            0x63F7 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x63FC); g.pc = 0x3DD8; return;
            }
            0x63FC => {
                g.tick(16); g.push16(0x63FF); g.pc = 0x0082; return;
            }
            0x63FF => {
                g.tick(16); g.push16(0x6402); g.pc = 0x3E03; return;
            }
            0x6402 => {
                g.tick(16);
                g.pc = 0x371B;
                return;
            }
            0x6405 => {
                g.tick(8); g.a = 0x43;
                g.tick(16); g.push16(0x640A); g.pc = 0x3EB4; return;
            }
            0x640A => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(16); g.push16(0x6414); g.pc = 0x139A; return;
            }
            0x6414 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6426;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6419;
                if g.should_yield() { return; }
                continue;
            }
            0x6419 => {
                g.tick(8); g.a = 0xA5;
                g.tick(16); g.push16(0x641E); g.pc = 0x3736; return;
            }
            0x641E => {
                g.tick(12); g.set_hl(0x6492);
                g.tick(16); g.push16(0x6424); g.pc = 0x3C36; return;
            }
            0x6424 => {
                g.tick(12);
                g.pc = 0x63CE;
                return;
            }
            0x6426 => {
                g.tick(12); g.set_hl(0x7D42);
                g.tick(8); g.b = 0x0B;
                g.tick(16); g.push16(0x642E); g.pc = 0x3E84; return;
            }
            0x642E => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x63CE;
                    return;
                }
                g.tick(8);
                g.pc = 0x6430;
                if g.should_yield() { return; }
                continue;
            }
            0x6430 => {
                g.tick(8); g.a = 0x1B;
                g.tick(16); g.push16(0x6435); g.pc = 0x3EB4; return;
            }
            0x6435 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6444;
                if g.should_yield() { return; }
                continue;
            }
            0x6444 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0x430A);
                g.tick(8); g.b = 0x3D;
                g.tick(8); g.d = 0x05;
                g.tick(16); g.push16(0x6456); g.pc = 0x3E84; return;
            }
            0x6456 => {
                g.tick(12); g.set_hl(0x4E18);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x645E); g.pc = 0x3E84; return;
            }
            0x645E => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6475;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6460;
                if g.should_yield() { return; }
                continue;
            }
            0x6460 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0xE0);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x646B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6467;
                if g.should_yield() { return; }
                continue;
            }
            0x6467 => {
                g.tick(8); g.alu_cp(0xE1);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6475;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x646B;
                if g.should_yield() { return; }
                continue;
            }
            0x646B => {
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD49B, g.a);
                g.tick(8); g.a = 0x85;
                g.tick(12); g.write8(0xD470, g.a);
                g.pc = 0x6475;
                if g.should_yield() { return; }
            }
            0x6475 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(16); g.push16(0x647F); g.pc = 0x2F35; return;
            }
            0x647F => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6480;
                if g.should_yield() { return; }
                continue;
            }
            0x6480 => {
                g.tick(16);
                g.pc = 0x64A5;
                if g.should_yield() { return; }
                continue;
            }
            0x6497 => {
                g.tick(12); g.set_hl(0x652C);
                g.tick(16); g.push16(0x649D); g.pc = 0x3C36; return;
            }
            0x649D => {
                g.tick(8); g.a = 0x8E;
                g.tick(16); g.push16(0x64A2); g.pc = 0x2238; return;
            }
            0x64A2 => {
                g.tick(16); g.push16(0x64A5); g.pc = 0x3852; return;
            }
            0x64A5 => {
                g.tick(12); g.set_hl(0xD31C);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF95, g.a);
                g.tick(16);
                g.pc = 0x2ABD;
                return;
            }
            0x64B0 => {
                g.tick(12); g.set_hl(0x6509);
                g.tick(12);
                g.pc = 0x64F8;
                return;
            }
            0x64B5 => {
                g.tick(12); g.set_hl(0x64FF);
                g.tick(12);
                g.pc = 0x64F8;
                return;
            }
            0x64BA => {
                g.tick(12); g.set_hl(0x6504);
                g.tick(12);
                g.pc = 0x64F8;
                return;
            }
            0x64BF => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(12); g.set_hl(0x6527);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x64CA => {
                g.tick(16); g.push16(0x64CD); g.pc = 0x3E03; return;
            }
            0x64CD => {
                g.tick(16); g.push16(0x64D0); g.pc = 0x371B; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_64d0(g: &mut Gb) {
    loop {
        match g.pc {
            0x64D0 => {
                g.tick(16); g.push16(0x64D3); g.pc = 0x3DDB; return;
            }
            0x64D3 => {
                g.tick(8); g.a = 0xC1;
                g.tick(12); g.write8(0xD07B, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(16); g.push16(0x64DD); g.pc = 0x3EB4; return;
            }
            0x64DD => {
                g.tick(12); g.set_hl(0x650E);
                g.tick(16); g.push16(0x64E3); g.pc = 0x3C36; return;
            }
            0x64E3 => {
                g.tick(12); g.set_hl(0x6513);
                g.tick(16); g.push16(0x64E9); g.pc = 0x3C36; return;
            }
            0x64E9 => {
                g.tick(12);
                g.pc = 0x64A5;
                return;
            }
            0x64EB => {
                g.tick(12); g.set_hl(0x6518);
                g.tick(12);
                g.pc = 0x64F8;
                if g.should_yield() { return; }
                continue;
            }
            0x64F0 => {
                g.tick(12); g.set_hl(0x6522);
                g.tick(12);
                g.pc = 0x64F8;
                if g.should_yield() { return; }
                continue;
            }
            0x64F5 => {
                g.tick(12); g.set_hl(0x651D);
                g.pc = 0x64F8;
                if g.should_yield() { return; }
            }
            0x64F8 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x6540 => {
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sbc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x654A;
                if g.should_yield() { return; }
            }
            0x654A => {
                g.tick(12); g.set_hl(0xD172);
                g.tick(12); g.set_bc(0x002C);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x6556); g.pc = 0x3A74; return;
            }
            0x6556 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_de(0xCD77);
                g.tick(8); g.a = 0x5E;
                g.tick(16); g.push16(0x655F); g.pc = 0x3EB4; return;
            }
            0x655F => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.c = 0x15;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_de(0xCD78);
                g.tick(8); g.b = 0x00;
                g.pc = 0x656A;
                if g.should_yield() { return; }
            }
            0x656A => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_cp(0x05);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x656F;
                if g.should_yield() { return; }
                continue;
            }
            0x656F => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x657C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6575;
                if g.should_yield() { return; }
                continue;
            }
            0x6575 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6582;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x657C;
                if g.should_yield() { return; }
                continue;
            }
            0x657C => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0xC0);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x6582); g.pc = 0x6586; return;
                }
                g.tick(12);
                g.pc = 0x6582;
                if g.should_yield() { return; }
                continue;
            }
            0x6582 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12);
                g.pc = 0x656A;
                if g.should_yield() { return; }
                continue;
            }
            0x6586 => {
                g.tick(8); g.push16(g.bc());
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF95, g.a);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x659A); g.pc = 0x38B2; return;
            }
            0x659A => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x0F);
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x65A5;
                if g.should_yield() { return; }
            }
            0x65A5 => {
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(8); g.alu_cp(0x08);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x65AD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65AB;
                if g.should_yield() { return; }
                continue;
            }
            0x65AB => {
                g.tick(8); g.a = 0x07;
                g.pc = 0x65AD;
                if g.should_yield() { return; }
            }
            0x65AD => {
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65B8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65B5;
                if g.should_yield() { return; }
                continue;
            }
            0x65B5 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65A5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65B8;
                if g.should_yield() { return; }
                continue;
            }
            0x65B8 => {
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x65BB => {
                g.tick(12); g.a = g.read8(0xCC49);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0xD172);
                g.tick(12); g.set_bc(0x002C);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65E4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65C7;
                if g.should_yield() { return; }
                continue;
            }
            0x65C7 => {
                g.tick(12); g.set_hl(0xD8AB);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65E4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65CD;
                if g.should_yield() { return; }
                continue;
            }
            0x65CD => {
                g.tick(12); g.set_hl(0xDA9D);
                g.tick(12); g.set_bc(0x0021);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65E4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65D6;
                if g.should_yield() { return; }
                continue;
            }
            0x65D6 => {
                g.tick(12); g.set_hl(0xDA66);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65DF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65DC;
                if g.should_yield() { return; }
                continue;
            }
            0x65DC => {
                g.tick(12); g.set_hl(0xD01B);
                g.pc = 0x65DF;
                if g.should_yield() { return; }
            }
            0x65DF => {
                g.tick(16); g.push16(0x65E2); g.pc = 0x662D; return;
            }
            0x65E2 => {
                g.tick(12);
                g.pc = 0x65E7;
                if g.should_yield() { return; }
                continue;
            }
            0x65E4 => {
                g.tick(16); g.push16(0x65E7); g.pc = 0x6627; return;
            }
            0x65E7 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x4000);
                g.tick(12); g.set_bc(0x0006);
                g.tick(16); g.push16(0x65F3); g.pc = 0x3A74; return;
            }
            0x65F3 => {
                g.tick(12); g.set_de(0xCD6D);
                g.tick(8); g.a = 0x0E;
                g.tick(16); g.push16(0x65FB); g.pc = 0x009D; return;
            }
            0x65FB => {
                g.tick(12); g.set_de(0xCD72);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_bc(0x0015);
                g.tick(12); g.a = g.read8(0xCC49);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x660F;
                    return;
                }
                g.tick(8);
                g.pc = 0x660C;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

