// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x04 (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_04_5ce7(g: &mut Gb) {
    loop {
        match g.pc {
            0x5CE7 => {
                g.tick(16); g.push16(0x5CEA); g.pc = 0x2F66; return;
            }
            0x5CEA => {
                g.tick(16);
                g.pc = 0x5C36;
                return;
            }
            0x5CED => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(16); g.push16(0x5CF7); g.pc = 0x139A; return;
            }
            0x5CF7 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0x5D09);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD355);
                g.tick(4); g.pc = g.hl(); return;
            }
            0x5D1B => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5E8A;
                    return;
                }
                g.tick(12);
                g.pc = 0x5D20;
                if g.should_yield() { return; }
                continue;
            }
            0x5D20 => {
                g.tick(16); g.push16(0x5D23); g.pc = 0x0712; return;
            }
            0x5D23 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D37;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D25;
                if g.should_yield() { return; }
                continue;
            }
            0x5D25 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(16); g.push16(0x5D2E); g.pc = 0x139A; return;
            }
            0x5D2E => {
                g.tick(12); g.set_hl(0x5E30);
                g.tick(16); g.push16(0x5D34); g.pc = 0x3C36; return;
            }
            0x5D34 => {
                g.tick(16);
                g.pc = 0x5C4C;
                return;
            }
            0x5D37 => {
                g.tick(16); g.push16(0x5D3A); g.pc = 0x2F9A; return;
            }
            0x5D3A => {
                g.tick(12); g.a = g.read8(0xD731);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D4C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D41;
                if g.should_yield() { return; }
                continue;
            }
            0x5D41 => {
                g.tick(16); g.push16(0x5D44); g.pc = 0x3683; return;
            }
            0x5D44 => {
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x5C36;
                return;
            }
            0x5D4C => {
                g.tick(16); g.push16(0x5D4F); g.pc = 0x1510; return;
            }
            0x5D4F => {
                g.tick(16);
                g.pc = 0x5E84;
                return;
            }
            0x5D52 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5E8A;
                    return;
                }
                g.tick(12);
                g.pc = 0x5D57;
                if g.should_yield() { return; }
                continue;
            }
            0x5D57 => {
                g.tick(8); g.a = 0x3C;
                g.tick(16); g.push16(0x5D5C); g.pc = 0x3EB4; return;
            }
            0x5D5C => {
                g.tick(12); g.a = g.read8(0xCD6A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5C4C;
                    return;
                }
                g.tick(12);
                g.pc = 0x5D63;
                if g.should_yield() { return; }
                continue;
            }
            0x5D63 => {
                g.tick(16);
                g.pc = 0x28D8;
                return;
            }
            0x5D66 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5E8A;
                    return;
                }
                g.tick(12);
                g.pc = 0x5D6B;
                if g.should_yield() { return; }
                continue;
            }
            0x5D6B => {
                g.tick(8); g.b = 0x3D;
                g.tick(12); g.set_hl(0x5B2D);
                g.tick(16); g.push16(0x5D73); g.pc = 0x3E84; return;
            }
            0x5D73 => {
                g.tick(12); g.set_hl(0xD727);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(1, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5C4C;
                    return;
                }
                g.tick(12);
                g.pc = 0x5D7D;
                if g.should_yield() { return; }
                continue;
            }
            0x5D7D => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0x54);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D88;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D84;
                if g.should_yield() { return; }
                continue;
            }
            0x5D84 => {
                g.tick(8); g.a = 0x01;
                g.tick(12);
                g.pc = 0x5D8A;
                if g.should_yield() { return; }
                continue;
            }
            0x5D88 => {
                g.tick(8); g.a = 0x02;
                g.pc = 0x5D8A;
                if g.should_yield() { return; }
            }
            0x5D8A => {
                g.tick(12); g.write8(0xD472, g.a);
                g.tick(8); g.a = 0x07;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.write8(0xD151, g.a);
                g.tick(16); g.push16(0x5D98); g.pc = 0x2FE4; return;
            }
            0x5D98 => {
                g.tick(12); g.a = g.read8(0xCD6A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5DA4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D9E;
                if g.should_yield() { return; }
                continue;
            }
            0x5D9E => {
                g.tick(16); g.push16(0x5DA1); g.pc = 0x3DD8; return;
            }
            0x5DA1 => {
                g.tick(16);
                g.pc = 0x5E84;
                return;
            }
            0x5DA4 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD472, g.a);
                g.tick(16);
                g.pc = 0x5C4C;
                return;
            }
            0x5DAB => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5E8A;
                    return;
                }
                g.tick(12);
                g.pc = 0x5DB0;
                if g.should_yield() { return; }
                continue;
            }
            0x5DB0 => {
                g.tick(8); g.a = 0x5B;
                g.tick(16); g.push16(0x5DB5); g.pc = 0x3EB4; return;
            }
            0x5DB5 => {
                g.tick(16); g.push16(0x5DB8); g.pc = 0x3DD8; return;
            }
            0x5DB8 => {
                g.tick(16);
                g.pc = 0x5E84;
                return;
            }
            0x5DBB => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5E8A;
                    return;
                }
                g.tick(12);
                g.pc = 0x5DC0;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_04_5dc0(g: &mut Gb) {
    loop {
        match g.pc {
            0x5DC0 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD35C, g.a);
                g.tick(12); g.set_hl(0x5DD0);
                g.tick(16); g.push16(0x5DCA); g.pc = 0x3C36; return;
            }
            0x5DCA => {
                g.tick(16); g.push16(0x5DCD); g.pc = 0x3DD8; return;
            }
            0x5DCD => {
                g.tick(16);
                g.pc = 0x5E84;
                if g.should_yield() { return; }
                continue;
            }
            0x5DD5 => {
                g.tick(8); g.a = 0x1D;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.write8(0xD151, g.a);
                g.tick(16); g.push16(0x5DE0); g.pc = 0x2FE4; return;
            }
            0x5DE0 => {
                g.tick(12); g.a = g.read8(0xCD6A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5C4C;
                    return;
                }
                g.tick(12);
                g.pc = 0x5DE7;
                if g.should_yield() { return; }
                continue;
            }
            0x5DE7 => {
                g.tick(16); g.push16(0x5DEA); g.pc = 0x3DD8; return;
            }
            0x5DEA => {
                g.tick(16);
                g.pc = 0x5E84;
                if g.should_yield() { return; }
                continue;
            }
            0x5DED => {
                g.tick(16); g.push16(0x5DF0); g.pc = 0x0712; return;
            }
            0x5DF0 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E04;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5DF2;
                if g.should_yield() { return; }
                continue;
            }
            0x5DF2 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(16); g.push16(0x5DFB); g.pc = 0x139A; return;
            }
            0x5DFB => {
                g.tick(12); g.set_hl(0x5E2B);
                g.tick(16); g.push16(0x5E01); g.pc = 0x3C36; return;
            }
            0x5E01 => {
                g.tick(16);
                g.pc = 0x5C4C;
                return;
            }
            0x5E04 => {
                g.tick(12); g.set_hl(0x5E26);
                g.tick(16); g.push16(0x5E0A); g.pc = 0x3C36; return;
            }
            0x5E0A => {
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5E14); g.pc = 0x1510; return;
            }
            0x5E14 => {
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xEF; g.write8(g.hl(), v_t);
                g.tick(8); g.c = 0x3C;
                g.tick(16); g.push16(0x5E20); g.pc = 0x372F; return;
            }
            0x5E20 => {
                g.tick(16); g.push16(0x5E23); g.pc = 0x3DD8; return;
            }
            0x5E23 => {
                g.tick(16);
                g.pc = 0x5E84;
                if g.should_yield() { return; }
                continue;
            }
            0x5E35 => {
                g.tick(12); g.set_hl(0xD18C);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x5E41); g.pc = 0x3A74; return;
            }
            0x5E41 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF95, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.b = 0x02;
                g.tick(16); g.push16(0x5E50); g.pc = 0x38B2; return;
            }
            0x5E50 => {
                g.tick(12); g.set_bc(0xFFDF);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5E76;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5E60;
                if g.should_yield() { return; }
                continue;
            }
            0x5E60 => {
                g.tick(12); g.a = g.read8(0xCC2B);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x14;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.write8(0xD151, g.a);
                g.tick(16); g.push16(0x5E6F); g.pc = 0x2FE4; return;
            }
            0x5E6F => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCC2B, g.a);
                g.tick(16);
                g.pc = 0x5C4C;
                return;
            }
            0x5E76 => {
                g.tick(12); g.set_hl(0x5E7F);
                g.tick(16); g.push16(0x5E7C); g.pc = 0x3C36; return;
            }
            0x5E7C => {
                g.tick(16);
                g.pc = 0x5C4C;
                return;
            }
            0x5E84 => {
                g.tick(16); g.push16(0x5E87); g.pc = 0x3DC2; return;
            }
            0x5E87 => {
                g.tick(16);
                g.pc = 0x28D8;
                return;
            }
            0x5E8A => {
                g.tick(12); g.set_hl(0x5E93);
                g.tick(16); g.push16(0x5E90); g.pc = 0x3C36; return;
            }
            0x5E90 => {
                g.tick(16);
                g.pc = 0x5C4C;
                return;
            }
            0x5E98 => {
                g.tick(12); g.set_hl(0xC3B4);
                g.tick(12); g.set_bc(0x0028);
                g.tick(8); g.a = 0x06;
                g.pc = 0x5EA0;
                if g.should_yield() { return; }
            }
            0x5EA0 => {
                g.tick(8); g.write8(g.hl(), 0x7F);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EA0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EA6;
                if g.should_yield() { return; }
                continue;
            }
            0x5EA6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EA7 => {
                g.tick(16); g.push16(0x5EAA); g.pc = 0x3700; return;
            }
            0x5EAA => {
                g.tick(16); g.push16(0x5EAD); g.pc = 0x3E03; return;
            }
            0x5EAD => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EBB;
                    return;
                }
                g.tick(8);
                g.pc = 0x5EB3;
                if g.should_yield() { return; }
                continue;
            }
            0x5EB3 => {
                g.tick(12); g.set_hl(0x5FD4);
                g.tick(16); g.push16(0x5EB9); g.pc = 0x3C36; return;
            }
            0x5EB9 => {
                g.tick(12);
                g.pc = 0x5EDD;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_04_5ebb(g: &mut Gb) {
    loop {
        match g.pc {
            0x5EBB => {
                g.tick(12); g.set_hl(0xCF8A);
                g.tick(8); g.write8(g.hl(), 0x1C);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0xD3);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF92, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCF93, g.a);
                g.tick(12); g.a = g.read8(0xCC2C);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(16); g.push16(0x5ED5); g.pc = 0x2AE0; return;
            }
            0x5ED5 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(12); g.write8(0xCC2C, g.a);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5EE9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EDD;
                if g.should_yield() { return; }
                continue;
            }
            0x5EDD => {
                g.tick(16); g.push16(0x5EE0); g.pc = 0x36F8; return;
            }
            0x5EE0 => {
                g.tick(16); g.push16(0x5EE3); g.pc = 0x36A3; return;
            }
            0x5EE3 => {
                g.tick(16); g.push16(0x5EE6); g.pc = 0x231C; return;
            }
            0x5EE6 => {
                g.tick(16);
                g.pc = 0x29E1;
                return;
            }
            0x5EE9 => {
                g.tick(8); g.a = 0x7F;
                g.tick(12); g.write8(0xC3F5, g.a);
                g.tick(12); g.write8(0xC41D, g.a);
                g.tick(12); g.write8(0xC445, g.a);
                g.tick(12); g.write8(0xC46D, g.a);
                g.tick(16); g.push16(0x5EFA); g.pc = 0x3BD9; return;
            }
            0x5EFA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0x06);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5F2E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5F06;
                if g.should_yield() { return; }
                continue;
            }
            0x5F06 => {
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x5F0E); g.pc = 0x3010; return;
            }
            0x5F0E => {
                g.tick(12); g.set_hl(0xCC24);
                g.tick(8); g.a = 0x0B;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x0E;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x03;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5F24); g.pc = 0x3AAB; return;
            }
            0x5F24 => {
                g.tick(16); g.push16(0x5F27); g.pc = 0x3BD9; return;
            }
            0x5F27 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5F2E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F2B;
                if g.should_yield() { return; }
                continue;
            }
            0x5F2B => {
                g.tick(16);
                g.pc = 0x5EA7;
                return;
            }
            0x5F2E => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x5F37); g.pc = 0x2EC4; return;
            }
            0x5F37 => {
                g.tick(16); g.push16(0x5F3A); g.pc = 0x3813; return;
            }
            0x5F3A => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0x06);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5F51;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F41;
                if g.should_yield() { return; }
                continue;
            }
            0x5F41 => {
                g.tick(12); g.a = g.read8(0xD731);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5F80;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F48;
                if g.should_yield() { return; }
                continue;
            }
            0x5F48 => {
                g.tick(12); g.set_hl(0x5FD9);
                g.tick(16); g.push16(0x5F4E); g.pc = 0x3C36; return;
            }
            0x5F4E => {
                g.tick(16);
                g.pc = 0x5EA7;
                return;
            }
            0x5F51 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FB4;
                    return;
                }
                g.tick(8);
                g.pc = 0x5F57;
                if g.should_yield() { return; }
                continue;
            }
            0x5F57 => {
                g.tick(12); g.write8(0xD151, g.a);
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0xC4);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5F91;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F61;
                if g.should_yield() { return; }
                continue;
            }
            0x5F61 => {
                g.tick(12); g.set_hl(0x6003);
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x5F6A); g.pc = 0x3DA7; return;
            }
            0x5F6A => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5F80;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F6C;
                if g.should_yield() { return; }
                continue;
            }
            0x5F6C => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.set_hl(0x5FDE);
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x5F78); g.pc = 0x3DA7; return;
            }
            0x5F78 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5F91;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F7A;
                if g.should_yield() { return; }
                continue;
            }
            0x5F7A => {
                g.tick(16); g.push16(0x5F7D); g.pc = 0x2FE4; return;
            }
            0x5F7D => {
                g.tick(16);
                g.pc = 0x5EA7;
                return;
            }
            0x5F80 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD151, g.a);
                g.tick(16); g.push16(0x5F87); g.pc = 0x2FE4; return;
            }
            0x5F87 => {
                g.tick(12); g.a = g.read8(0xCD6A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5EA7;
                    return;
                }
                g.tick(12);
                g.pc = 0x5F8E;
                if g.should_yield() { return; }
                continue;
            }
            0x5F8E => {
                g.tick(16);
                g.pc = 0x2A72;
                return;
            }
            0x5F91 => {
                g.tick(12); g.a = g.read8(0xCFCA);
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x5F98); g.pc = 0x2FE4; return;
            }
            0x5F98 => {
                g.tick(12); g.a = g.read8(0xCD6A);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5FAD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5FA0;
                if g.should_yield() { return; }
                continue;
            }
            0x5FA0 => {
                g.tick(16); g.push16(0x5FA3); g.pc = 0x3DD8; return;
            }
            0x5FA3 => {
                g.tick(16); g.push16(0x5FA6); g.pc = 0x3DC2; return;
            }
            0x5FA6 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16);
                g.pc = 0x5EAD;
                return;
            }
            0x5FAD => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16);
                g.pc = 0x5EA7;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_04_5fb4(g: &mut Gb) {
    loop {
        match g.pc {
            0x5FB4 => {
                g.tick(16); g.push16(0x5FB7); g.pc = 0x3001; return;
            }
            0x5FB7 => {
                g.tick(12); g.a = g.read8(0xD123);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FCB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FBD;
                if g.should_yield() { return; }
                continue;
            }
            0x5FBD => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(16); g.push16(0x5FC3); g.pc = 0x2F35; return;
            }
            0x5FC3 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5FCB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FC5;
                if g.should_yield() { return; }
                continue;
            }
            0x5FC5 => {
                g.tick(16); g.push16(0x5FC8); g.pc = 0x2C51; return;
            }
            0x5FC8 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FD1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FCB;
                if g.should_yield() { return; }
                continue;
            }
            0x5FCB => {
                g.tick(12); g.set_hl(0xD31C);
                g.tick(16); g.push16(0x5FD1); g.pc = 0x2FEC; return;
            }
            0x5FD1 => {
                g.tick(16);
                g.pc = 0x5EA7;
                return;
            }
            0x600A => {
                g.tick(16); g.push16(0x600D); g.pc = 0x3DF2; return;
            }
            0x600D => {
                g.tick(16); g.push16(0x6010); g.pc = 0x16DD; return;
            }
            0x6010 => {
                g.tick(16); g.push16(0x6013); g.pc = 0x231C; return;
            }
            0x6013 => {
                g.tick(8); g.a = g.read8(0xFFD7);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(16); g.push16(0x601C); g.pc = 0x604C; return;
            }
            0x601C => {
                g.tick(8); g.a = 0x2E;
                g.tick(16); g.push16(0x6021); g.pc = 0x3EB4; return;
            }
            0x6021 => {
                g.tick(8); g.b = 0x0D;
                g.tick(16); g.push16(0x6026); g.pc = 0x3E05; return;
            }
            0x6026 => {
                g.tick(16); g.push16(0x6029); g.pc = 0x3DE0; return;
            }
            0x6029 => {
                g.tick(16); g.push16(0x602C); g.pc = 0x3852; return;
            }
            0x602C => {
                g.tick(16); g.push16(0x602F); g.pc = 0x3DF2; return;
            }
            0x602F => {
                g.tick(16); g.push16(0x6032); g.pc = 0x3683; return;
            }
            0x6032 => {
                g.tick(16); g.push16(0x6035); g.pc = 0x36F8; return;
            }
            0x6035 => {
                g.tick(16); g.push16(0x6038); g.pc = 0x3E03; return;
            }
            0x6038 => {
                g.tick(16); g.push16(0x603B); g.pc = 0x2F66; return;
            }
            0x603B => {
                g.tick(8); g.b = 0x01;
                g.tick(12); g.set_hl(0x6F80);
                g.tick(16); g.push16(0x6043); g.pc = 0x3E84; return;
            }
            0x6043 => {
                g.tick(16); g.push16(0x6046); g.pc = 0x1E6F; return;
            }
            0x6046 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(16);
                g.pc = 0x29E9;
                return;
            }
            0x604C => {
                g.tick(12); g.set_de(0x5A97);
                g.tick(12); g.set_bc(0x0401);
                g.tick(8); g.a = 0x3B;
                g.tick(16); g.push16(0x6057); g.pc = 0x3EB4; return;
            }
            0x6057 => {
                g.tick(16); g.push16(0x605A); g.pc = 0x0061; return;
            }
            0x605A => {
                g.tick(12); g.set_hl(0xC3C8);
                g.tick(8); g.a = 0x7F;
                g.tick(16); g.push16(0x6062); g.pc = 0x618A; return;
            }
            0x6062 => {
                g.tick(12); g.set_hl(0xC3C9);
                g.tick(16); g.push16(0x6068); g.pc = 0x618A; return;
            }
            0x6068 => {
                g.tick(12); g.set_hl(0x9070);
                g.tick(12); g.set_de(0x9000);
                g.tick(12); g.set_bc(0x01C0);
                g.tick(16); g.push16(0x6074); g.pc = 0x00B1; return;
            }
            0x6074 => {
                g.tick(12); g.set_hl(0x5C24);
                g.tick(12); g.set_de(0x9770);
                g.tick(12); g.set_bc(0x0080);
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x6081); g.pc = 0x6131; return;
            }
            0x6081 => {
                g.tick(12); g.set_hl(0x5CB4);
                g.tick(12); g.set_de(0x9600);
                g.tick(12); g.set_bc(0x0170);
                g.tick(16); g.push16(0x608D); g.pc = 0x6131; return;
            }
            0x608D => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12); g.set_hl(0x5E24);
                g.tick(12); g.set_de(0x8D80);
                g.tick(16); g.push16(0x6097); g.pc = 0x6131; return;
            }
            0x6097 => {
                g.tick(12); g.set_hl(0x691B);
                g.tick(12); g.set_de(0x9200);
                g.tick(12); g.set_bc(0x0400);
                g.tick(8); g.a = 0x03;
                g.tick(16); g.push16(0x60A5); g.pc = 0x009D; return;
            }
            0x60A5 => {
                g.tick(12); g.set_hl(0x4E18);
                g.tick(12); g.set_de(0x00D0);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12); g.set_de(0x8D60);
                g.tick(12); g.set_bc(0x0010);
                g.tick(8); g.a = 0x04;
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x60B8); g.pc = 0x009D; return;
            }
            0x60B8 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12); g.set_hl(0x5CA4);
                g.tick(12); g.set_de(0x8D70);
                g.tick(16); g.push16(0x60C2); g.pc = 0x6131; return;
            }
            0x60C2 => {
                g.tick(16); g.push16(0x60C5); g.pc = 0x007B; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_04_60c5(g: &mut Gb) {
    loop {
        match g.pc {
            0x60C5 => {
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(8); g.a = 0x13;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x01);
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(16); g.push16(0x60D5); g.pc = 0x6152; return;
            }
            0x60D5 => {
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(8); g.a = 0x11;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x03);
                g.tick(12); g.set_hl(0xC469);
                g.tick(16); g.push16(0x60E5); g.pc = 0x6152; return;
            }
            0x60E5 => {
                g.tick(12); g.set_hl(0xC468);
                g.tick(8); g.a = 0xD7;
                g.tick(16); g.push16(0x60ED); g.pc = 0x618A; return;
            }
            0x60ED => {
                g.tick(12); g.set_hl(0xC47B);
                g.tick(16); g.push16(0x60F3); g.pc = 0x618A; return;
            }
            0x60F3 => {
                g.tick(12); g.set_hl(0xC45A);
                g.tick(12); g.set_de(0x6149);
                g.tick(16); g.push16(0x60FC); g.pc = 0x1723; return;
            }
            0x60FC => {
                g.tick(12); g.set_hl(0xC3CA);
                g.tick(12); g.set_de(0x6136);
                g.tick(16); g.push16(0x6105); g.pc = 0x1723; return;
            }
            0x6105 => {
                g.tick(12); g.set_hl(0xC3CF);
                g.tick(12); g.set_de(0xD157);
                g.tick(16); g.push16(0x610E); g.pc = 0x1723; return;
            }
            0x610E => {
                g.tick(12); g.set_hl(0xC3F8);
                g.tick(12); g.set_de(0xD346);
                g.tick(8); g.c = 0xE3;
                g.tick(16); g.push16(0x6119); g.pc = 0x13AD; return;
            }
            0x6119 => {
                g.tick(12); g.set_hl(0xC421);
                g.tick(12); g.set_de(0xDA40);
                g.tick(12); g.set_bc(0x4103);
                g.tick(16); g.push16(0x6125); g.pc = 0x3C5B; return;
            }
            0x6125 => {
                g.tick(8); g.write8(g.hl(), 0xD6);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.set_de(0xDA42);
                g.tick(12); g.set_bc(0x8102);
                g.tick(16);
                g.pc = 0x3C5B;
                return;
            }
            0x6131 => {
                g.tick(8); g.a = 0x3D;
                g.tick(16);
                g.pc = 0x009D;
                return;
            }
            0x6152 => {
                g.tick(8); g.a = 0x79;
                g.tick(12); g.set_de(0x7A7B);
                g.tick(16); g.push16(0x615A); g.pc = 0x6175; return;
            }
            0x615A => {
                g.tick(16); g.push16(0x615D); g.pc = 0x6182; return;
            }
            0x615D => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.c = 0x06;
                g.pc = 0x6165;
                if g.should_yield() { return; }
            }
            0x6165 => {
                g.tick(8); g.write8(g.hl(), 0x7C);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.write8(g.hl(), 0x78);
                g.tick(16); g.push16(0x616D); g.pc = 0x6182; return;
            }
            0x616D => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6165;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6170;
                if g.should_yield() { return; }
                continue;
            }
            0x6170 => {
                g.tick(8); g.a = 0x7D;
                g.tick(12); g.set_de(0x777E);
                g.pc = 0x6175;
                if g.should_yield() { return; }
            }
            0x6175 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.pc = 0x617B;
                if g.should_yield() { return; }
            }
            0x617B => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x617B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x617F;
                if g.should_yield() { return; }
                continue;
            }
            0x617F => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6182 => {
                g.tick(12); g.a = g.read8(0xCD3F);
                g.pc = 0x6185;
                if g.should_yield() { return; }
            }
            0x6185 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6185;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6189;
                if g.should_yield() { return; }
                continue;
            }
            0x6189 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x618A => {
                g.tick(12); g.set_de(0x0014);
                g.tick(8); g.c = 0x08;
                g.pc = 0x618F;
                if g.should_yield() { return; }
            }
            0x618F => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x618F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6194;
                if g.should_yield() { return; }
                continue;
            }
            0x6194 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6195 => {
                g.tick(12); g.a = g.read8(0xD72D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x1D10;
                    return;
                }
                g.tick(12);
                g.pc = 0x619D;
                if g.should_yield() { return; }
                continue;
            }
            0x619D => {
                g.tick(8); g.a = 0x3F;
                g.tick(16); g.push16(0x61A2); g.pc = 0x3EB4; return;
            }
            0x61A2 => {
                g.tick(16); g.push16(0x61A5); g.pc = 0x36F8; return;
            }
            0x61A5 => {
                g.tick(16);
                g.pc = 0x28CF;
                return;
            }
            0x61A8 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x61AE); g.pc = 0x16DD; return;
            }
            0x61AE => {
                g.tick(16); g.push16(0x61B1); g.pc = 0x231C; return;
            }
            0x61B1 => {
                g.tick(12); g.set_hl(0x5DF2);
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x61B9); g.pc = 0x3E84; return;
            }
            0x61B9 => {
                g.tick(16); g.push16(0x61BC); g.pc = 0x36F8; return;
            }
            0x61BC => {
                g.tick(16); g.push16(0x61BF); g.pc = 0x36A3; return;
            }
            0x61BF => {
                g.tick(16); g.push16(0x61C2); g.pc = 0x231C; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_04_61c2(g: &mut Gb) {
    loop {
        match g.pc {
            0x61C2 => {
                g.tick(16);
                g.pc = 0x29E1;
                return;
            }
            0x61C5 => {
                g.tick(16); g.push16(0x61C8); g.pc = 0x6205; return;
            }
            0x61C8 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(16); g.push16(0x61CE); g.pc = 0x61D7; return;
            }
            0x61CE => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(16); g.push16(0x61D4); g.pc = 0x61D7; return;
            }
            0x61D4 => {
                g.tick(16);
                g.pc = 0x5886;
                return;
            }
            0x61D7 => {
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x0028);
                g.tick(16); g.push16(0x61E1); g.pc = 0x3A74; return;
            }
            0x61E1 => {
                g.tick(8); g.c = 0x28;
                g.tick(8); g.a = 0x7F;
                g.pc = 0x61E5;
                if g.should_yield() { return; }
            }
            0x61E5 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x61E5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x61E9;
                if g.should_yield() { return; }
                continue;
            }
            0x61E9 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.set_hl(0xC300);
                g.tick(12); g.set_bc(0x0010);
                g.tick(16); g.push16(0x61F3); g.pc = 0x3A74; return;
            }
            0x61F3 => {
                g.tick(12); g.set_de(0x0004);
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.pc = 0x61F7;
                if g.should_yield() { return; }
            }
            0x61F7 => {
                g.tick(8); g.write8(g.hl(), 0xA0);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x61F7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x61FD;
                if g.should_yield() { return; }
                continue;
            }
            0x61FD => {
                g.tick(16); g.push16(0x6200); g.pc = 0x373E; return;
            }
            0x6200 => {
                g.tick(8); g.a = 0xAE;
                g.tick(16);
                g.pc = 0x2238;
                return;
            }
            0x6205 => {
                g.tick(12); g.a = g.read8(0xCC35);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6213;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x620B;
                if g.should_yield() { return; }
                continue;
            }
            0x620B => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6213 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(12); g.a = g.read8(0xCC35);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x622D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6225;
                if g.should_yield() { return; }
                continue;
            }
            0x6225 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x622D => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0xD163);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6240;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x623F;
                if g.should_yield() { return; }
                continue;
            }
            0x623F => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x6240;
                if g.should_yield() { return; }
            }
            0x6240 => {
                g.tick(12); g.a = g.read8(0xCC35);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6248;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6247;
                if g.should_yield() { return; }
                continue;
            }
            0x6247 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x6248;
                if g.should_yield() { return; }
            }
            0x6248 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF95, g.a);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = g.read8(0xFF95);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.set_hl(0xD16A);
                g.tick(12); g.set_bc(0x002C);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(16); g.push16(0x625C); g.pc = 0x3A74; return;
            }
            0x625C => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_de(0xCC97);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x6266); g.pc = 0x00B1; return;
            }
            0x6266 => {
                g.tick(12); g.set_hl(0xD16A);
                g.tick(12); g.set_bc(0x002C);
                g.tick(12); g.a = g.read8(0xCC35);
                g.tick(16); g.push16(0x6272); g.pc = 0x3A74; return;
            }
            0x6272 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x627A); g.pc = 0x00B1; return;
            }
            0x627A => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.set_hl(0xCC97);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x6284); g.pc = 0x00B1; return;
            }
            0x6284 => {
                g.tick(12); g.set_hl(0xD272);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(16); g.push16(0x628D); g.pc = 0x3A6A; return;
            }
            0x6288 => {
                g.tick(8); g.h = 0xCC;
                g.tick(16); g.push16(0x628D); g.pc = 0x3A6A; return;
            }
            0x628D => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_de(0xCC97);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x6297); g.pc = 0x00B1; return;
            }
            0x6297 => {
                g.tick(12); g.set_hl(0xD272);
                g.tick(12); g.a = g.read8(0xCC35);
                g.tick(16); g.push16(0x62A0); g.pc = 0x3A6A; return;
            }
            0x62A0 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x62A8); g.pc = 0x00B1; return;
            }
            0x62A8 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.set_hl(0xCC97);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x62B2); g.pc = 0x00B1; return;
            }
            0x62B2 => {
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(16); g.push16(0x62BB); g.pc = 0x3A6A; return;
            }
            0x62BA => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.pc = 0x62BB;
                if g.should_yield() { return; }
            }
            0x62BB => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_de(0xCC97);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x62C5); g.pc = 0x00B1; return;
            }
            0x62C5 => {
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(12); g.a = g.read8(0xCC35);
                g.tick(16); g.push16(0x62CE); g.pc = 0x3A6A; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_04_62ce(g: &mut Gb) {
    loop {
        match g.pc {
            0x62CE => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x62D6); g.pc = 0x00B1; return;
            }
            0x62D6 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.set_hl(0xCC97);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x62E0); g.pc = 0x00B1; return;
            }
            0x62E0 => {
                g.tick(12); g.a = g.read8(0xCC35);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x62F0 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(16); g.push16(0x62F9); g.pc = 0x132F; return;
            }
            0x62F9 => {
                g.tick(12); g.set_hl(0xD0CB);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xD0DF);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.c = 0x00;
                g.tick(12); g.set_hl(0x632D);
                g.pc = 0x6306;
                if g.should_yield() { return; }
            }
            0x6306 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6319;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x630B;
                if g.should_yield() { return; }
                continue;
            }
            0x630B => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6311;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x630E;
                if g.should_yield() { return; }
                continue;
            }
            0x630E => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(12);
                g.pc = 0x6306;
                if g.should_yield() { return; }
                continue;
            }
            0x6311 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.b = 0x02;
                g.tick(8); g.a = 0x10;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x6319 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.c = 0x00;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x631D => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0x632D);
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x637F => {
                g.tick(8); g.alu_cp(0x6A);
                g.tick(8); g.alu_cp(0x92);
                g.tick(8); g.alu_or(0x9A);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(8); g.write8(g.hl(), 0x3E);
                g.tick(8); g.alu_add_hl(g.sp);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x63AF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6390;
                if g.should_yield() { return; }
                continue;
            }
            0x6390 => {
                g.tick(4); g.do_stop(); g.pc = 0x6392; return;
            }
            0x6392 => {
                g.tick(4); g.op_rra();
                g.tick(8); g.c = 0x0E;
                g.pc = 0x6395;
                return;
            }
            0x63AF => {
                g.tick(4);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x63B6;
                if g.should_yield() { return; }
                continue;
            }
            0x63B6 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x63B7;
                if g.should_yield() { return; }
                continue;
            }
            0x63B7 => {
                g.tick(8); g.a = g.read8(0xFFF0);
                g.tick(12); let v_w = g.alu_add_sp(0xF8); g.set_hl(v_w);
                g.tick(12); let v_w = g.alu_add_sp(0xF8); g.set_hl(v_w);
                g.pc = 0x63BD;
                return;
            }
            0x64AC => {
                g.tick(4); g.op_rra();
                g.tick(4); g.op_rra();
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.op_rra();
                g.tick(12); g.set_de(0x181F);
                g.tick(4); g.op_rra();
                g.tick(4); g.op_rla();
                g.tick(4);
                g.tick(4);
                g.tick(8); g.write8(0xFFE0, g.a);
                g.tick(8); g.a = g.read8(0xFFF0);
                g.tick(12); let v_w = g.alu_add_sp(0xF8); g.set_hl(v_w);
                g.tick(12); let v_w = g.alu_add_sp(0xF8); g.set_hl(v_w);
                g.pc = 0x64BF;
                return;
            }
            0x7765 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x77AB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x776C;
                if g.should_yield() { return; }
                continue;
            }
            0x776C => {
                g.tick(12); g.a = g.read8(0xCFE7);
                g.tick(12); g.set_hl(0xD8A7);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x7778); g.pc = 0x3A74; return;
            }
            0x7778 => {
                g.tick(12); g.a = g.read8(0xCFE8);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x777F); g.pc = 0x16DD; return;
            }
            0x777F => {
                g.tick(8); g.b = 0x09;
                g.tick(16); g.push16(0x7784); g.pc = 0x3E05; return;
            }
            0x7784 => {
                g.tick(12); g.set_hl(0x41CF);
                g.tick(8); g.b = 0x3D;
                g.tick(16); g.push16(0x778C); g.pc = 0x3E84; return;
            }
            0x778C => {
                g.tick(12); g.a = g.read8(0xCF0B);
                g.tick(8); g.alu_cp(0x01);
                g.tick(12); g.set_de(0x781D);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x779E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7796;
                if g.should_yield() { return; }
                continue;
            }
            0x7796 => {
                g.tick(12); g.set_de(0x7825);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x779E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x779B;
                if g.should_yield() { return; }
                continue;
            }
            0x779B => {
                g.tick(12); g.set_de(0x782E);
                g.pc = 0x779E;
                if g.should_yield() { return; }
            }
            0x779E => {
                g.tick(12); g.set_hl(0xC446);
                g.tick(16); g.push16(0x77A4); g.pc = 0x1723; return;
            }
            0x77A4 => {
                g.tick(8); g.c = 0xC8;
                g.tick(16); g.push16(0x77A9); g.pc = 0x372F; return;
            }
            0x77A9 => {
                g.tick(12);
                g.pc = 0x77CA;
                if g.should_yield() { return; }
                continue;
            }
            0x77AB => {
                g.tick(12); g.a = g.read8(0xCF0B);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x77DD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x77B1;
                if g.should_yield() { return; }
                continue;
            }
            0x77B1 => {
                g.tick(12); g.set_hl(0xCCE5);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x77CA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x77BA;
                if g.should_yield() { return; }
                continue;
            }
            0x77BA => {
                g.tick(12); g.set_de(0xD348);
                g.tick(8); g.c = 0x03;
                g.tick(8); g.a = 0x0B;
                g.tick(16); g.push16(0x77C4); g.pc = 0x3EB4; return;
            }
            0x77C4 => {
                g.tick(12); g.set_hl(0x7835);
                g.tick(16); g.push16(0x77CA); g.pc = 0x3C36; return;
            }
            0x77CA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCCD4, g.a);
                g.tick(8); g.a = 0x2A;
                g.tick(16); g.push16(0x77D3); g.pc = 0x3EB4; return;
            }
            0x77D3 => {
                g.tick(8); g.d = 0x82;
                g.tick(12); g.set_hl(0x4E5A);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x77DD); g.pc = 0x3E84; return;
            }
            0x77DD => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD082, g.a);
                g.tick(12); g.write8(0xC02A, g.a);
                g.tick(12); g.write8(0xD056, g.a);
                g.tick(12); g.write8(0xD059, g.a);
                g.tick(12); g.write8(0xD05E, g.a);
                g.tick(12); g.write8(0xD058, g.a);
                g.tick(12); g.write8(0xD11E, g.a);
                g.tick(12); g.write8(0xD11F, g.a);
                g.tick(12); g.write8(0xD077, g.a);
                g.tick(12); g.set_hl(0xCC2B);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xCC36, g.a);
                g.tick(12); g.set_hl(0xD05F);
                g.tick(8); g.b = 0x18;
                g.pc = 0x7808;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_04_7808(g: &mut Gb) {
    loop {
        match g.pc {
            0x7808 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7808;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x780C;
                if g.should_yield() { return; }
                continue;
            }
            0x780C => {
                g.tick(12); g.set_hl(0xD72B);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x7814); g.pc = 0x373E; return;
            }
            0x7814 => {
                g.tick(16); g.push16(0x7817); g.pc = 0x3DF2; return;
            }
            0x7817 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xD42E, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x783A => {
                g.tick(12); g.a = g.read8(0xCC57);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x783F;
                if g.should_yield() { return; }
                continue;
            }
            0x783F => {
                g.tick(12); g.a = g.read8(0xD735);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7844;
                if g.should_yield() { return; }
                continue;
            }
            0x7844 => {
                g.tick(12); g.set_hl(0x41E6);
                g.tick(8); g.b = 0x03;
                g.tick(16); g.push16(0x784C); g.pc = 0x3E84; return;
            }
            0x784C => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7852;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x784E;
                if g.should_yield() { return; }
                continue;
            }
            0x784E => {
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7852 => {
                g.tick(12); g.set_hl(0x476C);
                g.tick(8); g.b = 0x3A;
                g.tick(16); g.push16(0x785A); g.pc = 0x3E84; return;
            }
            0x785A => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x784E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x785C;
                if g.should_yield() { return; }
                continue;
            }
            0x785C => {
                g.tick(12); g.a = g.read8(0xD0DA);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7868;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7862;
                if g.should_yield() { return; }
                continue;
            }
            0x7862 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x78CF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7865;
                if g.should_yield() { return; }
                continue;
            }
            0x7865 => {
                g.tick(12); g.write8(0xD0DA, g.a);
                g.pc = 0x7868;
                if g.should_yield() { return; }
            }
            0x7868 => {
                g.tick(12); g.set_hl(0xC45C);
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(12); g.a = g.read8(0xD534);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                g.tick(12); g.a = g.read8(0xD886);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x788E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7875;
                if g.should_yield() { return; }
                continue;
            }
            0x7875 => {
                g.tick(8); g.a = 0x14;
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                g.tick(12); g.a = g.read8(0xD8A3);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x788E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x787D;
                if g.should_yield() { return; }
                continue;
            }
            0x787D => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x25);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x78DC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7884;
                if g.should_yield() { return; }
                continue;
            }
            0x7884 => {
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x78DC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x788B;
                if g.should_yield() { return; }
                continue;
            }
            0x788B => {
                g.tick(12); g.a = g.read8(0xD886);
                g.pc = 0x788E;
                if g.should_yield() { return; }
            }
            0x788E => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFD3);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x78DC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7894;
                if g.should_yield() { return; }
                continue;
            }
            0x7894 => {
                g.tick(8); g.a = g.read8(0xFFD4);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0x78E2);
                g.pc = 0x789A;
                if g.should_yield() { return; }
            }
            0x789A => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x78A1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x789E;
                if g.should_yield() { return; }
                continue;
            }
            0x789E => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x789A;
                if g.should_yield() { return; }
                continue;
            }
            0x78A1 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(12); g.set_hl(0xD887);
                g.tick(12); g.a = g.read8(0xC45C);
                g.tick(8); g.alu_cp(0x14);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x78AF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x78AC;
                if g.should_yield() { return; }
                continue;
            }
            0x78AC => {
                g.tick(12); g.set_hl(0xD8A4);
                g.pc = 0x78AF;
                if g.should_yield() { return; }
            }
            0x78AF => {
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.write8(0xCFD7, g.a);
                g.tick(12); g.a = g.read8(0xD0DA);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x78E0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x78C3;
                if g.should_yield() { return; }
                continue;
            }
            0x78C3 => {
                g.tick(12); g.a = g.read8(0xD18B);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD126);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x78DC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x78CD;
                if g.should_yield() { return; }
                continue;
            }
            0x78CD => {
                g.tick(12);
                g.pc = 0x78E0;
                if g.should_yield() { return; }
                continue;
            }
            0x78CF => {
                g.tick(12); g.write8(0xD0DA, g.a);
                g.tick(8); g.a = 0xD2;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x78D9); g.pc = 0x3C29; return;
            }
            0x78D9 => {
                g.tick(16); g.push16(0x78DC); g.pc = 0x2817; return;
            }
            0x78DC => {
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x78E0 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x78F6 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.a = g.read8(0xCFD1);
                g.tick(12); g.set_hl(0xD022);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7907;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7901;
                if g.should_yield() { return; }
                continue;
            }
            0x7901 => {
                g.tick(12); g.a = g.read8(0xCFCB);
                g.tick(12); g.set_hl(0xCFF3);
                g.pc = 0x7907;
                if g.should_yield() { return; }
            }
            0x7907 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xD0D6);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD0D7);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.c); g.c = v_r;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_cp(0xA5);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x791D;
                    return;
                }
                g.tick(8);
                g.pc = 0x7919;
                if g.should_yield() { return; }
                continue;
            }
            0x7919 => {
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.c); g.c = v_r;
                g.pc = 0x791D;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

