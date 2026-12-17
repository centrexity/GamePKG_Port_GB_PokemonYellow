// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x0F (part 2).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_0f_4ee8(g: &mut Gb) {
    loop {
        match g.pc {
            0x4EE8 => {
                g.tick(12); g.set_hl(0xCFE5);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EFB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EF4;
                if g.should_yield() { return; }
                continue;
            }
            0x4EF4 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x06;
                g.tick(16);
                g.pc = 0x4F44;
                if g.should_yield() { return; }
                continue;
            }
            0x4EFB => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.a = 0x30;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x4F05); g.pc = 0x38A5; return;
            }
            0x4F05 => {
                g.tick(12); g.set_hl(0xCFF3);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F2F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F11;
                if g.should_yield() { return; }
                continue;
            }
            0x4F11 => {
                g.tick(8); g.a = g.read8(0xFF99);
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(8);
                let v_r = g.cb_rr(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.write8(0xFF97, g.a);
                g.pc = 0x4F2F;
                if g.should_yield() { return; }
            }
            0x4F2F => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(8); g.write8(0xFF95, g.a);
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16); g.push16(0x4F3D); g.pc = 0x38B2; return;
            }
            0x4F3D => {
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.a = 0x06;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x4F44;
                if g.should_yield() { return; }
            }
            0x4F44 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF93, g.a);
                g.tick(12); g.set_hl(0xC3CA);
                g.tick(16); g.push16(0x4F4E); g.pc = 0x10F8; return;
            }
            0x4F4E => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xCF1D);
                g.pc = 0x4F55;
                if g.should_yield() { return; }
            }
            0x4F55 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(16); g.push16(0x4F59); g.pc = 0x3E0F; return;
            }
            0x4F59 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4F5C;
                if g.should_yield() { return; }
                continue;
            }
            0x4F5C => {
                g.tick(8); g.b = 0x01;
                g.tick(16);
                g.pc = 0x3E05;
                return;
            }
            0x4F61 => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.b = 0x02;
                g.pc = 0x4F66;
                if g.should_yield() { return; }
            }
            0x4F66 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x50);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F76;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F6C;
                if g.should_yield() { return; }
                continue;
            }
            0x4F6C => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x50);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F76;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F72;
                if g.should_yield() { return; }
                continue;
            }
            0x4F72 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F66;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F76;
                if g.should_yield() { return; }
                continue;
            }
            0x4F76 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F78 => {
                g.tick(16); g.push16(0x4F7B); g.pc = 0x371B; return;
            }
            0x4F7B => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F8A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F81;
                if g.should_yield() { return; }
                continue;
            }
            0x4F81 => {
                g.tick(16); g.push16(0x4F84); g.pc = 0x4E1F; return;
            }
            0x4F84 => {
                g.tick(16); g.push16(0x4F87); g.pc = 0x7020; return;
            }
            0x4F87 => {
                g.tick(16); g.push16(0x4F8A); g.pc = 0x370F; return;
            }
            0x4F8A => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(8); g.alu_cp(0x02);
                g.tick(8); g.a = 0x0B;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F95;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F93;
                if g.should_yield() { return; }
                continue;
            }
            0x4F93 => {
                g.tick(8); g.a = 0x1B;
                g.pc = 0x4F95;
                if g.should_yield() { return; }
            }
            0x4F95 => {
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x4F9B); g.pc = 0x3010; return;
            }
            0x4F9B => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FA9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FA2;
                if g.should_yield() { return; }
                continue;
            }
            0x4FA2 => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FA9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FA6;
                if g.should_yield() { return; }
                continue;
            }
            0x4FA6 => {
                g.tick(16);
                g.pc = 0x4FF8;
                if g.should_yield() { return; }
                continue;
            }
            0x4FA9 => {
                g.tick(12); g.set_hl(0xD157);
                g.tick(12); g.set_de(0xD886);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x4FB5); g.pc = 0x00B1; return;
            }
            0x4FB5 => {
                g.tick(12); g.set_hl(0x4FE7);
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FC1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FBE;
                if g.should_yield() { return; }
                continue;
            }
            0x4FBE => {
                g.tick(12); g.set_hl(0x4FEF);
                g.pc = 0x4FC1;
                if g.should_yield() { return; }
            }
            0x4FC1 => {
                g.tick(12); g.set_de(0xD157);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x4FCA); g.pc = 0x00B1; return;
            }
            0x4FCA => {
                g.tick(12); g.set_hl(0xC4C1);
                g.tick(8); g.write8(g.hl(), 0xED);
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x4FD4); g.pc = 0x372F; return;
            }
            0x4FD4 => {
                g.tick(8); g.write8(g.hl(), 0x7F);
                g.tick(12); g.set_hl(0xC4E9);
                g.tick(8); g.write8(g.hl(), 0xED);
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x4FE0); g.pc = 0x372F; return;
            }
            0x4FE0 => {
                g.tick(8); g.write8(g.hl(), 0xEC);
                g.tick(8); g.a = 0x02;
                g.tick(16);
                g.pc = 0x50E4;
                return;
            }
            0x4FF8 => {
                g.tick(12); g.a = g.read8(0xCC2D);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.write8(0xCC2A, g.a);
                g.tick(8); g.alu_sub(0x02);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x500D;
                    return;
                }
                g.tick(8);
                g.pc = 0x5005;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_5005(g: &mut Gb) {
    loop {
        match g.pc {
            0x5005 => {
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.write8(0xCC2A, g.a);
                g.tick(12);
                g.pc = 0x504C;
                if g.should_yield() { return; }
                continue;
            }
            0x500D => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(8); g.alu_cp(0x02);
                g.tick(8); g.a = 0x7F;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5020;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5016;
                if g.should_yield() { return; }
                continue;
            }
            0x5016 => {
                g.tick(12); g.write8(0xC4C7, g.a);
                g.tick(12); g.write8(0xC4EF, g.a);
                g.tick(8); g.b = 0x09;
                g.tick(12);
                g.pc = 0x5034;
                if g.should_yield() { return; }
                continue;
            }
            0x5020 => {
                g.tick(12); g.write8(0xC4C5, g.a);
                g.tick(12); g.write8(0xC4ED, g.a);
                g.tick(12); g.set_hl(0xC4BF);
                g.tick(12); g.set_de(0xDA46);
                g.tick(12); g.set_bc(0x0102);
                g.tick(16); g.push16(0x5032); g.pc = 0x3C5B; return;
            }
            0x5027 => {
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x502B); g.pc = 0x4611; return;
                }
                g.tick(12);
                g.pc = 0x502B;
                if g.should_yield() { return; }
                continue;
            }
            0x502B => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x0201;
                    return;
                }
                g.tick(12);
                g.pc = 0x502E;
                if g.should_yield() { return; }
                continue;
            }
            0x502E => {
                g.tick(12); g.set_bc(0x5BCD);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x5032;
                if g.should_yield() { return; }
            }
            0x5032 => {
                g.tick(8); g.b = 0x01;
                g.pc = 0x5034;
                if g.should_yield() { return; }
            }
            0x5034 => {
                g.tick(12); g.set_hl(0xCC24);
                g.tick(8); g.a = 0x0E;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x11);
                g.tick(16); g.push16(0x5046); g.pc = 0x3AAB; return;
            }
            0x5046 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x504C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x504A;
                if g.should_yield() { return; }
                continue;
            }
            0x504A => {
                g.tick(12);
                g.pc = 0x5092;
                if g.should_yield() { return; }
                continue;
            }
            0x504C => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(8); g.alu_cp(0x02);
                g.tick(8); g.a = 0x7F;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x505F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5055;
                if g.should_yield() { return; }
                continue;
            }
            0x5055 => {
                g.tick(12); g.write8(0xC4C1, g.a);
                g.tick(12); g.write8(0xC4E9, g.a);
                g.tick(8); g.b = 0x0F;
                g.tick(12);
                g.pc = 0x5073;
                if g.should_yield() { return; }
                continue;
            }
            0x505F => {
                g.tick(12); g.write8(0xC4B9, g.a);
                g.tick(12); g.write8(0xC4E1, g.a);
                g.tick(12); g.set_hl(0xC4BF);
                g.tick(12); g.set_de(0xDA46);
                g.tick(12); g.set_bc(0x0102);
                g.tick(16); g.push16(0x5071); g.pc = 0x3C5B; return;
            }
            0x5071 => {
                g.tick(8); g.b = 0x0D;
                g.pc = 0x5073;
                if g.should_yield() { return; }
            }
            0x5073 => {
                g.tick(12); g.set_hl(0xCC24);
                g.tick(8); g.a = 0x0E;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x21;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(16); g.push16(0x5086); g.pc = 0x3AAB; return;
            }
            0x5086 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x500D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x508A;
                if g.should_yield() { return; }
                continue;
            }
            0x508A => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.alu_add(0x02);
                g.tick(12); g.write8(0xCC26, g.a);
                g.pc = 0x5092;
                if g.should_yield() { return; }
            }
            0x5092 => {
                g.tick(16); g.push16(0x5095); g.pc = 0x3BD9; return;
            }
            0x5095 => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50CE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x509C;
                if g.should_yield() { return; }
                continue;
            }
            0x509C => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(8); g.alu_cp(0x02);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(12); g.write8(0xCC2D, g.a);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50B5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50A9;
                if g.should_yield() { return; }
                continue;
            }
            0x50A9 => {
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50B0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50AD;
                if g.should_yield() { return; }
                continue;
            }
            0x50AD => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12);
                g.pc = 0x50B5;
                if g.should_yield() { return; }
                continue;
            }
            0x50B0 => {
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50B5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50B4;
                if g.should_yield() { return; }
                continue;
            }
            0x50B4 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.pc = 0x50B5;
                if g.should_yield() { return; }
            }
            0x50B5 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50E4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50B8;
                if g.should_yield() { return; }
                continue;
            }
            0x50B8 => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50C6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50BF;
                if g.should_yield() { return; }
                continue;
            }
            0x50BF => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD11F, g.a);
                g.tick(16);
                g.pc = 0x371B;
                return;
            }
            0x50C6 => {
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(16);
                g.pc = 0x5162;
                return;
            }
            0x50CE => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5301;
                    return;
                }
                g.tick(12);
                g.pc = 0x50D6;
                if g.should_yield() { return; }
                continue;
            }
            0x50D6 => {
                g.tick(12); g.set_hl(0x50DF);
                g.tick(16); g.push16(0x50DC); g.pc = 0x3C36; return;
            }
            0x50DC => {
                g.tick(16);
                g.pc = 0x4F78;
                return;
            }
            0x50E4 => {
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x51CD;
                    return;
                }
                g.tick(12);
                g.pc = 0x50E9;
                if g.should_yield() { return; }
                continue;
            }
            0x50E9 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50F9;
                    return;
                }
                g.tick(8);
                g.pc = 0x50F0;
                if g.should_yield() { return; }
                continue;
            }
            0x50F0 => {
                g.tick(12); g.set_hl(0x51C8);
                g.tick(16); g.push16(0x50F6); g.pc = 0x3C36; return;
            }
            0x50F6 => {
                g.tick(16);
                g.pc = 0x4F78;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_50f9(g: &mut Gb) {
    loop {
        match g.pc {
            0x50F9 => {
                g.tick(16); g.push16(0x50FC); g.pc = 0x36EC; return;
            }
            0x50FC => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x510A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5103;
                if g.should_yield() { return; }
                continue;
            }
            0x5103 => {
                g.tick(8); g.a = 0x15;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12);
                g.pc = 0x5162;
                if g.should_yield() { return; }
                continue;
            }
            0x510A => {
                g.tick(16); g.push16(0x510D); g.pc = 0x371B; return;
            }
            0x510D => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5116;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5113;
                if g.should_yield() { return; }
                continue;
            }
            0x5113 => {
                g.tick(16); g.push16(0x5116); g.pc = 0x4E1F; return;
            }
            0x5116 => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5123;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x511D;
                if g.should_yield() { return; }
                continue;
            }
            0x511D => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5123;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5121;
                if g.should_yield() { return; }
                continue;
            }
            0x5121 => {
                g.tick(12);
                g.pc = 0x5134;
                if g.should_yield() { return; }
                continue;
            }
            0x5123 => {
                g.tick(12); g.set_hl(0x5130);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xCF8A, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xCF8B, g.a);
                g.tick(12);
                g.pc = 0x513F;
                if g.should_yield() { return; }
                continue;
            }
            0x5134 => {
                g.tick(12); g.set_hl(0xD31C);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xCF8A, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xCF8B, g.a);
                g.pc = 0x513F;
                if g.should_yield() { return; }
            }
            0x513F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF92, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCF93, g.a);
                g.tick(12); g.a = g.read8(0xCC2C);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(16); g.push16(0x5151); g.pc = 0x2AE0; return;
            }
            0x5151 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(12); g.write8(0xCC2C, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xCC37, g.a);
                g.tick(12); g.write8(0xCC35, g.a);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x4F78;
                    return;
                }
                g.tick(12);
                g.pc = 0x5162;
                if g.should_yield() { return; }
                continue;
            }
            0x5162 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x516B); g.pc = 0x2EC4; return;
            }
            0x516B => {
                g.tick(16); g.push16(0x516E); g.pc = 0x3813; return;
            }
            0x516E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD151, g.a);
                g.tick(16); g.push16(0x5175); g.pc = 0x2FE4; return;
            }
            0x5175 => {
                g.tick(16); g.push16(0x5178); g.pc = 0x6FE7; return;
            }
            0x5178 => {
                g.tick(16); g.push16(0x517B); g.pc = 0x0082; return;
            }
            0x517B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x519F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5186;
                if g.should_yield() { return; }
                continue;
            }
            0x5186 => {
                g.tick(12); g.a = g.read8(0xCD6A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x510A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x518D;
                if g.should_yield() { return; }
                continue;
            }
            0x518D => {
                g.tick(12); g.a = g.read8(0xD061);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x519F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5194;
                if g.should_yield() { return; }
                continue;
            }
            0x5194 => {
                g.tick(12); g.set_hl(0xD069);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x519F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x519A;
                if g.should_yield() { return; }
                continue;
            }
            0x519A => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.pc = 0x519F;
                if g.should_yield() { return; }
            }
            0x519F => {
                g.tick(12); g.a = g.read8(0xD11B);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51BA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51A5;
                if g.should_yield() { return; }
                continue;
            }
            0x51A5 => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51B5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51AC;
                if g.should_yield() { return; }
                continue;
            }
            0x51AC => {
                g.tick(16); g.push16(0x51AF); g.pc = 0x371B; return;
            }
            0x51AF => {
                g.tick(16); g.push16(0x51B2); g.pc = 0x4E1F; return;
            }
            0x51B2 => {
                g.tick(16); g.push16(0x51B5); g.pc = 0x3DDB; return;
            }
            0x51B5 => {
                g.tick(16); g.push16(0x51B8); g.pc = 0x3DE0; return;
            }
            0x51B8 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x51BA => {
                g.tick(16); g.push16(0x51BD); g.pc = 0x3DE0; return;
            }
            0x51BD => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD11B, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCF0B, g.a);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x51CD => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5301;
                    return;
                }
                g.tick(12);
                g.pc = 0x51D1;
                if g.should_yield() { return; }
                continue;
            }
            0x51D1 => {
                g.tick(16); g.push16(0x51D4); g.pc = 0x36EC; return;
            }
            0x51D4 => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51E3;
                    return;
                }
                g.tick(8);
                g.pc = 0x51DB;
                if g.should_yield() { return; }
                continue;
            }
            0x51DB => {
                g.tick(8); g.a = 0x16;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(16);
                g.pc = 0x5162;
                if g.should_yield() { return; }
                continue;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_51e3(g: &mut Gb) {
    loop {
        match g.pc {
            0x51E3 => {
                g.tick(16); g.push16(0x51E6); g.pc = 0x371B; return;
            }
            0x51E6 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(16); g.push16(0x51F0); g.pc = 0x11C8; return;
            }
            0x51F0 => {
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x521C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x51F3;
                if g.should_yield() { return; }
                continue;
            }
            0x51F3 => {
                g.tick(16); g.push16(0x51F6); g.pc = 0x0082; return;
            }
            0x51F6 => {
                g.tick(16); g.push16(0x51F9); g.pc = 0x3DF2; return;
            }
            0x51F9 => {
                g.tick(16); g.push16(0x51FC); g.pc = 0x6FE7; return;
            }
            0x51FC => {
                g.tick(16); g.push16(0x51FF); g.pc = 0x36F8; return;
            }
            0x51FF => {
                g.tick(16); g.push16(0x5202); g.pc = 0x3E03; return;
            }
            0x5202 => {
                g.tick(16); g.push16(0x5205); g.pc = 0x3DE0; return;
            }
            0x5205 => {
                g.tick(16);
                g.pc = 0x4F78;
                return;
            }
            0x5208 => {
                g.tick(12); g.set_hl(0xC487);
                g.tick(12); g.set_bc(0x0081);
                g.tick(8); g.a = 0x7F;
                g.tick(16); g.push16(0x5213); g.pc = 0x166E; return;
            }
            0x5213 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD07C, g.a);
                g.pc = 0x5217;
                if g.should_yield() { return; }
            }
            0x5217 => {
                g.tick(16); g.push16(0x521A); g.pc = 0x11DD; return;
            }
            0x521A => {
                g.tick(12);
                g.pc = 0x51F0;
                if g.should_yield() { return; }
                continue;
            }
            0x521C => {
                g.tick(8); g.a = 0x0C;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x5224); g.pc = 0x3010; return;
            }
            0x5224 => {
                g.tick(12); g.set_hl(0xCC24);
                g.tick(8); g.a = 0x0C;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.a = 0x02;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x03;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5239); g.pc = 0x3AAB; return;
            }
            0x5239 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5208;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x523D;
                if g.should_yield() { return; }
                continue;
            }
            0x523D => {
                g.tick(16); g.push16(0x5240); g.pc = 0x3BD9; return;
            }
            0x5240 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51F3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5247;
                if g.should_yield() { return; }
                continue;
            }
            0x5247 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5291;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x524A;
                if g.should_yield() { return; }
                continue;
            }
            0x524A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(12); g.set_hl(0xD16A);
                g.tick(16); g.push16(0x5254); g.pc = 0x0082; return;
            }
            0x5254 => {
                g.tick(8); g.a = 0x36;
                g.tick(16); g.push16(0x5259); g.pc = 0x3EB4; return;
            }
            0x5259 => {
                g.tick(8); g.a = 0x37;
                g.tick(16); g.push16(0x525E); g.pc = 0x3EB4; return;
            }
            0x525E => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(12); g.a = g.read8(0xD067);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                g.tick(12); g.set_hl(0x57AF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5289;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x526C;
                if g.should_yield() { return; }
                continue;
            }
            0x526C => {
                g.tick(12); g.a = g.read8(0xCCF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0x566E);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5289;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5275;
                if g.should_yield() { return; }
                continue;
            }
            0x5275 => {
                g.tick(12); g.a = g.read8(0xCFE4);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(16); g.push16(0x5281); g.pc = 0x132F; return;
            }
            0x5281 => {
                g.tick(12); g.set_de(0x9000);
                g.tick(16); g.push16(0x5287); g.pc = 0x143E; return;
            }
            0x5287 => {
                g.tick(12);
                g.pc = 0x528E;
                if g.should_yield() { return; }
                continue;
            }
            0x5289 => {
                g.tick(8); g.b = 0x1E;
                g.tick(16); g.push16(0x528E); g.pc = 0x3E84; return;
            }
            0x528E => {
                g.tick(16);
                g.pc = 0x51E3;
                if g.should_yield() { return; }
                continue;
            }
            0x5291 => {
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52A4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x529B;
                if g.should_yield() { return; }
                continue;
            }
            0x529B => {
                g.tick(12); g.set_hl(0x52FC);
                g.tick(16); g.push16(0x52A1); g.pc = 0x3C36; return;
            }
            0x52A1 => {
                g.tick(16);
                g.pc = 0x5208;
                if g.should_yield() { return; }
                continue;
            }
            0x52A4 => {
                g.tick(16); g.push16(0x52A7); g.pc = 0x4AFC; return;
            }
            0x52A7 => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5208;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x52AA;
                if g.should_yield() { return; }
                continue;
            }
            0x52AA => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(16); g.push16(0x52B2); g.pc = 0x3DF2; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_52b2(g: &mut Gb) {
    loop {
        match g.pc {
            0x52B2 => {
                g.tick(16); g.push16(0x52B5); g.pc = 0x0082; return;
            }
            0x52B5 => {
                g.tick(16); g.push16(0x52B8); g.pc = 0x6FE7; return;
            }
            0x52B8 => {
                g.tick(16); g.push16(0x52BB); g.pc = 0x371B; return;
            }
            0x52BB => {
                g.tick(16); g.push16(0x52BE); g.pc = 0x3E03; return;
            }
            0x52BE => {
                g.tick(16); g.push16(0x52C1); g.pc = 0x3DE0; return;
            }
            0x52C1 => {
                g.tick(12); g.set_hl(0x415D);
                g.tick(8); g.b = 0x3D;
                g.tick(16); g.push16(0x52C9); g.pc = 0x3E84; return;
            }
            0x52C9 => {
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x52CE); g.pc = 0x372F; return;
            }
            0x52CE => {
                g.tick(16); g.push16(0x52D1); g.pc = 0x4D97; return;
            }
            0x52D1 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.write8(0xCC2F, g.a);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xD057);
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x52E3); g.pc = 0x3EB4; return;
            }
            0x52E3 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12); g.set_hl(0xCCF5);
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x52EC); g.pc = 0x3EB4; return;
            }
            0x52EC => {
                g.tick(16); g.push16(0x52EF); g.pc = 0x4C10; return;
            }
            0x52EF => {
                g.tick(16); g.push16(0x52F2); g.pc = 0x4CFB; return;
            }
            0x52F2 => {
                g.tick(16); g.push16(0x52F5); g.pc = 0x370F; return;
            }
            0x52F5 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5301 => {
                g.tick(16); g.push16(0x5304); g.pc = 0x371B; return;
            }
            0x5304 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.set_hl(0xD028);
                g.tick(12); g.set_de(0xCFF9);
                g.tick(16); g.push16(0x5312); g.pc = 0x4B1E; return;
            }
            0x5312 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD11E, g.a);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5318;
                if g.should_yield() { return; }
                continue;
            }
            0x5318 => {
                g.tick(12); g.a = g.read8(0xCD6A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x531D;
                if g.should_yield() { return; }
                continue;
            }
            0x531D => {
                g.tick(16);
                g.pc = 0x4F78;
                return;
            }
            0x5320 => {
                g.tick(12); g.a = g.read8(0xCCDB);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x537B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5326;
                if g.should_yield() { return; }
                continue;
            }
            0x5326 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5396;
                    return;
                }
                g.tick(8);
                g.pc = 0x5329;
                if g.should_yield() { return; }
                continue;
            }
            0x5329 => {
                g.tick(12);
                g.pc = 0x5350;
                if g.should_yield() { return; }
                continue;
            }
            0x532B => {
                g.tick(12); g.set_de(0xD0DB);
                g.tick(12); g.set_bc(0x0004);
                g.tick(16); g.push16(0x5334); g.pc = 0x00B1; return;
            }
            0x5334 => {
                g.tick(12); g.set_hl(0x5B06);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x533C); g.pc = 0x3E84; return;
            }
            0x533C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x533D => {
                g.tick(12); g.set_de(0xD0E0);
                g.tick(8); g.a = g.read8(0xFFFA);
                g.tick(8);
                g.a = g.a | 0x04;
                g.tick(8); g.write8(0xFFFA, g.a);
                g.tick(16); g.push16(0x5349); g.pc = 0x1723; return;
            }
            0x5349 => {
                g.tick(8); g.a = g.read8(0xFFFA);
                g.tick(8);
                g.a = g.a & 0xFB;
                g.tick(8); g.write8(0xFFFA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5350 => {
                g.tick(16); g.push16(0x5353); g.pc = 0x555F; return;
            }
            0x5353 => {
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5354;
                if g.should_yield() { return; }
                continue;
            }
            0x5354 => {
                g.tick(12); g.set_hl(0xD01B);
                g.tick(16); g.push16(0x535A); g.pc = 0x532B; return;
            }
            0x535A => {
                g.tick(12); g.set_hl(0xC494);
                g.tick(12); g.set_bc(0x040E);
                g.tick(4); g.ime = false; g.ime_delay = 0;
                g.tick(16); g.push16(0x5364); g.pc = 0x16F0; return;
            }
            0x5364 => {
                g.tick(12); g.set_hl(0xC494);
                g.tick(8); g.write8(g.hl(), 0x7A);
                g.tick(12); g.set_hl(0xC49A);
                g.tick(8); g.write8(g.hl(), 0x7E);
                g.tick(4); if !g.ime { g.ime_delay = 1; }
                g.tick(12); g.set_hl(0xC4AA);
                g.pc = 0x5372; if g.should_yield() { return; }
                g.tick(16); g.push16(0x5375); g.pc = 0x533D; return;
            }
            0x5375 => {
                g.tick(8); g.b = 0x05;
                g.tick(8); g.a = 0x0C;
                g.tick(12);
                g.pc = 0x53B8;
                return;
            }
            0x537B => {
                g.tick(12); g.set_hl(0xCFEC);
                g.tick(16); g.push16(0x5381); g.pc = 0x532B; return;
            }
            0x5381 => {
                g.tick(12); g.set_hl(0xC42C);
                g.tick(12); g.set_bc(0x040E);
                g.tick(16); g.push16(0x538A); g.pc = 0x16F0; return;
            }
            0x538A => {
                g.tick(12); g.set_hl(0xC442);
                g.tick(16); g.push16(0x5390); g.pc = 0x533D; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_5390(g: &mut Gb) {
    loop {
        match g.pc {
            0x5390 => {
                g.tick(8); g.b = 0x01;
                g.tick(8); g.a = 0x07;
                g.tick(12);
                g.pc = 0x53B8;
                if g.should_yield() { return; }
                continue;
            }
            0x5396 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD172);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x53A2); g.pc = 0x3A74; return;
            }
            0x53A2 => {
                g.tick(16); g.push16(0x53A5); g.pc = 0x532B; return;
            }
            0x53A5 => {
                g.tick(12); g.set_hl(0xC430);
                g.tick(12); g.set_bc(0x040E);
                g.tick(16); g.push16(0x53AE); g.pc = 0x16F0; return;
            }
            0x53AE => {
                g.tick(12); g.set_hl(0xC446);
                g.tick(16); g.push16(0x53B4); g.pc = 0x533D; return;
            }
            0x53B4 => {
                g.tick(8); g.b = 0x05;
                g.tick(8); g.a = 0x07;
                g.pc = 0x53B8;
                if g.should_yield() { return; }
            }
            0x53B8 => {
                g.tick(12); g.set_hl(0xCC24);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCCDB);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53C9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53C5;
                if g.should_yield() { return; }
                continue;
            }
            0x53C5 => {
                g.tick(12); g.a = g.read8(0xCC2E);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x53C9;
                if g.should_yield() { return; }
            }
            0x53C9 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCD6C);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCCDB);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.b = 0xC1;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53F0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53D9;
                if g.should_yield() { return; }
                continue;
            }
            0x53D9 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.b = 0xC3;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53F0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53DE;
                if g.should_yield() { return; }
                continue;
            }
            0x53DE => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53F0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53E5;
                if g.should_yield() { return; }
                continue;
            }
            0x53E5 => {
                g.tick(12); g.a = g.read8(0xD732);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                g.tick(8); g.b = 0xC7;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53F0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53EE;
                if g.should_yield() { return; }
                continue;
            }
            0x53EE => {
                g.tick(8); g.b = 0xFF;
                g.pc = 0x53F0;
                if g.should_yield() { return; }
            }
            0x53F0 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCCDB);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53FD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53F9;
                if g.should_yield() { return; }
                continue;
            }
            0x53F9 => {
                g.tick(12); g.a = g.read8(0xCC2E);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x53FD;
                if g.should_yield() { return; }
            }
            0x53FD => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x53FE;
                if g.should_yield() { return; }
            }
            0x53FE => {
                g.tick(12); g.a = g.read8(0xCCDB);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5412;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5404;
                if g.should_yield() { return; }
                continue;
            }
            0x5404 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x542E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5407;
                if g.should_yield() { return; }
                continue;
            }
            0x5407 => {
                g.tick(12); g.set_hl(0xC4B9);
                g.tick(12); g.set_de(0x54B8);
                g.tick(16); g.push16(0x5410); g.pc = 0x1723; return;
            }
            0x5410 => {
                g.tick(12);
                g.pc = 0x542E;
                if g.should_yield() { return; }
                continue;
            }
            0x5412 => {
                g.tick(12); g.a = g.read8(0xD732);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x542E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5419;
                if g.should_yield() { return; }
                continue;
            }
            0x5419 => {
                g.tick(16); g.push16(0x541C); g.pc = 0x5629; return;
            }
            0x541C => {
                g.tick(12); g.a = g.read8(0xCC35);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x542E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5422;
                if g.should_yield() { return; }
                continue;
            }
            0x5422 => {
                g.tick(12); g.set_hl(0xC4A9);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_bc(0x0014);
                g.tick(16); g.push16(0x542C); g.pc = 0x3A74; return;
            }
            0x542C => {
                g.tick(8); g.write8(g.hl(), 0xEC);
                g.pc = 0x542E;
                if g.should_yield() { return; }
            }
            0x542E => {
                g.tick(12); g.set_hl(0xFFFA);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5436); g.pc = 0x3AAB; return;
            }
            0x5436 => {
                g.tick(12); g.set_hl(0xFFFA);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x54C9;
                    return;
                }
                g.tick(12);
                g.pc = 0x5440;
                if g.should_yield() { return; }
                continue;
            }
            0x5440 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x54DD;
                    return;
                }
                g.tick(12);
                g.pc = 0x5445;
                if g.should_yield() { return; }
                continue;
            }
            0x5445 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x55A0;
                    return;
                }
                g.tick(12);
                g.pc = 0x544A;
                if g.should_yield() { return; }
                continue;
            }
            0x544A => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCCDB);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5461;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x545F;
                if g.should_yield() { return; }
                continue;
            }
            0x545F => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5461 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCC2E, g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x546A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5468;
                if g.should_yield() { return; }
                continue;
            }
            0x5468 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x546A => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x546C;
                if g.should_yield() { return; }
                continue;
            }
            0x546C => {
                g.tick(12); g.set_hl(0xD02C);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x3F);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54A2;
                    return;
                }
                g.tick(8);
                g.pc = 0x547B;
                if g.should_yield() { return; }
                continue;
            }
            0x547B => {
                g.tick(12); g.a = g.read8(0xD06C);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x549D;
                    return;
                }
                g.tick(8);
                g.pc = 0x5486;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_5486(g: &mut Gb) {
    loop {
        match g.pc {
            0x5486 => {
                g.tick(12); g.a = g.read8(0xD063);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x548D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x548D;
                if g.should_yield() { return; }
                continue;
            }
            0x548D => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(12); g.set_hl(0xD01B);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCCDC, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x549D => {
                g.tick(12); g.set_hl(0x54B3);
                g.tick(12);
                g.pc = 0x54A5;
                if g.should_yield() { return; }
                continue;
            }
            0x54A2 => {
                g.tick(12); g.set_hl(0x54AE);
                g.pc = 0x54A5;
                if g.should_yield() { return; }
            }
            0x54A5 => {
                g.tick(16); g.push16(0x54A8); g.pc = 0x3C36; return;
            }
            0x54A8 => {
                g.tick(16); g.push16(0x54AB); g.pc = 0x371B; return;
            }
            0x54AB => {
                g.tick(16);
                g.pc = 0x5320;
                return;
            }
            0x54C9 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x53FE;
                    return;
                }
                g.tick(12);
                g.pc = 0x54D0;
                if g.should_yield() { return; }
                continue;
            }
            0x54D0 => {
                g.tick(16); g.push16(0x54D3); g.pc = 0x3BE6; return;
            }
            0x54D3 => {
                g.tick(12); g.a = g.read8(0xCD6C);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(16);
                g.pc = 0x53FE;
                return;
            }
            0x54DD => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCD6C);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x53FE;
                    return;
                }
                g.tick(12);
                g.pc = 0x54EA;
                if g.should_yield() { return; }
                continue;
            }
            0x54EA => {
                g.tick(16); g.push16(0x54ED); g.pc = 0x3BE6; return;
            }
            0x54ED => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(16);
                g.pc = 0x53FE;
                return;
            }
            0x555F => {
                g.tick(8); g.a = 0xA5;
                g.tick(12); g.write8(0xCCDC, g.a);
                g.tick(12); g.a = g.read8(0xD06C);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0xD02C);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5578;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x556D;
                if g.should_yield() { return; }
                continue;
            }
            0x556D => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(8); g.alu_and(0x3F);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5576;
                if g.should_yield() { return; }
                continue;
            }
            0x5576 => {
                g.tick(12);
                g.pc = 0x558E;
                if g.should_yield() { return; }
                continue;
            }
            0x5578 => {
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.d = 0x05;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x5580;
                if g.should_yield() { return; }
            }
            0x5580 => {
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x558B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5583;
                if g.should_yield() { return; }
                continue;
            }
            0x5583 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5580;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5588;
                if g.should_yield() { return; }
                continue;
            }
            0x5588 => {
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(12);
                g.pc = 0x5580;
                if g.should_yield() { return; }
                continue;
            }
            0x558B => {
                g.tick(8); g.alu_and(0x3F);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x558E;
                if g.should_yield() { return; }
                continue;
            }
            0x558E => {
                g.tick(12); g.set_hl(0x559B);
                g.tick(16); g.push16(0x5594); g.pc = 0x3C36; return;
            }
            0x5594 => {
                g.tick(8); g.c = 0x3C;
                g.tick(16); g.push16(0x5599); g.pc = 0x372F; return;
            }
            0x5599 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x55A0 => {
                g.tick(12); g.a = g.read8(0xD063);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5320;
                    return;
                }
                g.tick(12);
                g.pc = 0x55A8;
                if g.should_yield() { return; }
                continue;
            }
            0x55A8 => {
                g.tick(12); g.a = g.read8(0xCC35);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5620;
                    return;
                }
                g.tick(8);
                g.pc = 0x55AE;
                if g.should_yield() { return; }
                continue;
            }
            0x55AE => {
                g.tick(12); g.set_hl(0xD01B);
                g.tick(16); g.push16(0x55B4); g.pc = 0x5606; return;
            }
            0x55B4 => {
                g.tick(12); g.set_hl(0xD02C);
                g.tick(16); g.push16(0x55BA); g.pc = 0x5606; return;
            }
            0x55BA => {
                g.tick(12); g.set_hl(0xD06C);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55D6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55C9;
                if g.should_yield() { return; }
                continue;
            }
            0x55C9 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC35);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x55E7;
                if g.should_yield() { return; }
                continue;
            }
            0x55D6 => {
                g.tick(12); g.a = g.read8(0xCC35);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55E7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55DC;
                if g.should_yield() { return; }
                continue;
            }
            0x55DC => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x55E7;
                if g.should_yield() { return; }
            }
            0x55E7 => {
                g.tick(12); g.set_hl(0xD172);
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x55F3); g.pc = 0x3A74; return;
            }
            0x55F3 => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x55F7); g.pc = 0x5606; return;
            }
            0x55F7 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0015);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(16); g.push16(0x55FF); g.pc = 0x5606; return;
            }
            0x55FF => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(16);
                g.pc = 0x5320;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_5606(g: &mut Gb) {
    loop {
        match g.pc {
            0x5606 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCC35);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5620 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(16);
                g.pc = 0x5320;
                return;
            }
            0x5629 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xC440);
                g.tick(12); g.set_bc(0x0309);
                g.tick(16); g.push16(0x5635); g.pc = 0x16F0; return;
            }
            0x5635 => {
                g.tick(12); g.a = g.read8(0xD06C);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5651;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x563B;
                if g.should_yield() { return; }
                continue;
            }
            0x563B => {
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5651;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5646;
                if g.should_yield() { return; }
                continue;
            }
            0x5646 => {
                g.tick(12); g.set_hl(0xC469);
                g.tick(12); g.set_de(0x56C7);
                g.tick(16); g.push16(0x564F); g.pc = 0x1723; return;
            }
            0x564F => {
                g.tick(12);
                g.pc = 0x56C0;
                if g.should_yield() { return; }
                continue;
            }
            0x5651 => {
                g.tick(12); g.set_hl(0xCC26);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(12); g.set_hl(0xD01B);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCCDC, g.a);
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(12); g.set_hl(0x65BB);
                g.tick(8); g.b = 0x03;
                g.tick(16); g.push16(0x5679); g.pc = 0x3E84; return;
            }
            0x5679 => {
                g.tick(12); g.set_hl(0xCC26);
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xD02C);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x3F);
                g.tick(12); g.write8(0xCD6D, g.a);
                g.tick(12); g.set_hl(0xC455);
                g.tick(12); g.set_de(0x56D1);
                g.tick(16); g.push16(0x5693); g.pc = 0x1723; return;
            }
            0x5693 => {
                g.tick(12); g.set_hl(0xC483);
                g.tick(8); g.write8(g.hl(), 0xF3);
                g.tick(12); g.set_hl(0xC459);
                g.tick(8); g.write8(g.hl(), 0xF3);
                g.tick(12); g.set_hl(0xC481);
                g.tick(12); g.set_de(0xCD6D);
                g.tick(12); g.set_bc(0x0102);
                g.tick(16); g.push16(0x56A9); g.pc = 0x3C5B; return;
            }
            0x56A9 => {
                g.tick(12); g.set_hl(0xC484);
                g.tick(12); g.set_de(0xD11D);
                g.tick(12); g.set_bc(0x0102);
                g.tick(16); g.push16(0x56B5); g.pc = 0x3C5B; return;
            }
            0x56B5 => {
                g.tick(16); g.push16(0x56B8); g.pc = 0x6C44; return;
            }
            0x56B8 => {
                g.tick(12); g.set_hl(0xC46A);
                g.tick(8); g.a = 0x5D;
                g.tick(16); g.push16(0x56C0); g.pc = 0x3EB4; return;
            }
            0x56C0 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16);
                g.pc = 0x3DDB;
                return;
            }
            0x56D6 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_sub(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5702;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56DD;
                if g.should_yield() { return; }
                continue;
            }
            0x56DD => {
                g.tick(16); g.push16(0x56E0); g.pc = 0x370F; return;
            }
            0x56E0 => {
                g.tick(16); g.push16(0x56E3); g.pc = 0x5777; return;
            }
            0x56E3 => {
                g.tick(16); g.push16(0x56E6); g.pc = 0x371B; return;
            }
            0x56E6 => {
                g.tick(12); g.a = g.read8(0xCC3E);
                g.tick(8); g.alu_cp(0x0E);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5773;
                    return;
                }
                g.tick(12);
                g.pc = 0x56EE;
                if g.should_yield() { return; }
                continue;
            }
            0x56EE => {
                g.tick(8); g.alu_cp(0x0D);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5722;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56F2;
                if g.should_yield() { return; }
                continue;
            }
            0x56F2 => {
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x56F5;
                if g.should_yield() { return; }
                continue;
            }
            0x56F5 => {
                g.tick(12); g.write8(0xCCE2, g.a);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0xCFEC);
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12);
                g.pc = 0x576F;
                return;
            }
            0x5702 => {
                g.tick(12); g.a = g.read8(0xD067);
                g.tick(8); g.alu_and(0x60);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5708;
                if g.should_yield() { return; }
                continue;
            }
            0x5708 => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x12);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x570F;
                if g.should_yield() { return; }
                continue;
            }
            0x570F => {
                g.tick(12); g.a = g.read8(0xCFE8);
                g.tick(8); g.alu_and(0x27);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5715;
                if g.should_yield() { return; }
                continue;
            }
            0x5715 => {
                g.tick(12); g.a = g.read8(0xD066);
                g.tick(8); g.alu_and(0x21);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x571B;
                if g.should_yield() { return; }
                continue;
            }
            0x571B => {
                g.tick(12); g.a = g.read8(0xD061);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5726;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5722;
                if g.should_yield() { return; }
                continue;
            }
            0x5722 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12);
                g.pc = 0x576F;
                return;
            }
            0x5726 => {
                g.tick(12); g.set_hl(0xCFED);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5735;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x572D;
                if g.should_yield() { return; }
                continue;
            }
            0x572D => {
                g.tick(12); g.a = g.read8(0xD071);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = 0xA5;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x576F;
                    return;
                }
                g.tick(8);
                g.pc = 0x5735;
                if g.should_yield() { return; }
                continue;
            }
            0x5735 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5743;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x573B;
                if g.should_yield() { return; }
                continue;
            }
            0x573B => {
                g.tick(12); g.set_hl(0x569C);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x5743); g.pc = 0x3E84; return;
            }
            0x5743 => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x5747); g.pc = 0x7027; return;
            }
            0x5747 => {
                g.tick(8); g.b = 0x01;
                g.tick(8); g.alu_cp(0x3F);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x575B;
                    return;
                }
                g.tick(8);
                g.pc = 0x574D;
                if g.should_yield() { return; }
                continue;
            }
            0x574D => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.alu_cp(0x7F);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x575B;
                    return;
                }
                g.tick(8);
                g.pc = 0x5753;
                if g.should_yield() { return; }
                continue;
            }
            0x5753 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.alu_cp(0xBE);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x575B;
                    return;
                }
                g.tick(8);
                g.pc = 0x5759;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

