// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x01 (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_01_4e08(g: &mut Gb) {
    loop {
        match g.pc {
            0x4E08 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC107, g.a);
                g.tick(12); g.write8(0xC108, g.a);
                g.tick(16); g.push16(0x4E12); g.pc = 0x4E32; return;
            }
            0x4E12 => {
                g.tick(12);
                g.pc = 0x4E21;
                if g.should_yield() { return; }
                continue;
            }
            0x4E14 => {
                g.tick(12); g.a = g.read8(0xD735);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E21;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E1B;
                if g.should_yield() { return; }
                continue;
            }
            0x4E18 => {
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E21;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E1B;
                if g.should_yield() { return; }
                continue;
            }
            0x4E1B => {
                g.tick(16); g.push16(0x4E1E); g.pc = 0x5274; return;
            }
            0x4E1E => {
                g.tick(16); g.push16(0x4E21); g.pc = 0x4E32; return;
            }
            0x4E21 => {
                g.tick(8); g.a = g.read8(0xFF93);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xD534);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                g.tick(8); g.a = 0x00;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E2E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E2C;
                if g.should_yield() { return; }
                continue;
            }
            0x4E2C => {
                g.tick(8); g.a = 0x80;
                g.pc = 0x4E2E;
                if g.should_yield() { return; }
            }
            0x4E2E => {
                g.tick(12); g.write8(0xC207, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E32 => {
                g.tick(12); g.a = g.read8(0xC108);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(12); g.write8(0xC102, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E3E => {
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(12); g.set_hl(0xD4E3);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCF14, g.a);
                g.tick(8); g.h = 0xC1;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4FFF;
                    return;
                }
                g.tick(12);
                g.pc = 0x4E58;
                if g.should_yield() { return; }
                continue;
            }
            0x4E58 => {
                g.tick(16); g.push16(0x4E5B); g.pc = 0x503F; return;
            }
            0x4E5B => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4E5C;
                if g.should_yield() { return; }
                continue;
            }
            0x4E5C => {
                g.tick(8); g.h = 0xC1;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4FD1;
                    return;
                }
                g.tick(12);
                g.pc = 0x4E68;
                if g.should_yield() { return; }
                continue;
            }
            0x4E68 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCFC3);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4FC5;
                    return;
                }
                g.tick(12);
                g.pc = 0x4E71;
                if g.should_yield() { return; }
                continue;
            }
            0x4E71 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4FA9;
                    return;
                }
                g.tick(12);
                g.pc = 0x4E77;
                if g.should_yield() { return; }
                continue;
            }
            0x4E77 => {
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4F61;
                    return;
                }
                g.tick(12);
                g.pc = 0x4E7C;
                if g.should_yield() { return; }
                continue;
            }
            0x4E7C => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5357;
                    return;
                }
                g.tick(12);
                g.pc = 0x4E81;
                if g.should_yield() { return; }
                continue;
            }
            0x4E81 => {
                g.tick(12); g.a = g.read8(0xCFC4);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4E86;
                if g.should_yield() { return; }
                continue;
            }
            0x4E86 => {
                g.tick(16); g.push16(0x4E89); g.pc = 0x5012; return;
            }
            0x4E89 => {
                g.tick(8); g.h = 0xC2;
                g.pc = 0x4E8B;
                if g.should_yield() { return; }
            }
            0x4E8B => {
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x06);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x4E92;
                if g.should_yield() { return; }
            }
            0x4E92 => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4ED4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4E95;
                if g.should_yield() { return; }
                continue;
            }
            0x4E95 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4ED4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4E99;
                if g.should_yield() { return; }
                continue;
            }
            0x4E99 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCF0F);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0xCC5B);
                g.tick(16); g.push16(0x4EA8); g.pc = 0x5192; return;
            }
            0x4EA8 => {
                g.tick(8); g.alu_cp(0xE0);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4F43;
                    return;
                }
                g.tick(12);
                g.pc = 0x4EAD;
                if g.should_yield() { return; }
                continue;
            }
            0x4EAD => {
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EBF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EB1;
                if g.should_yield() { return; }
                continue;
            }
            0x4EB1 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(12); g.write8(0xCD3A, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4EBF => {
                g.tick(8); g.alu_cp(0xFE);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4ECB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EC3;
                if g.should_yield() { return; }
                continue;
            }
            0x4EC3 => {
                g.tick(8); g.write8(g.hl(), 0x01);
                g.tick(12); g.set_de(0xCC5B);
                g.tick(16); g.push16(0x4ECB); g.pc = 0x5192; return;
            }
            0x4ECB => {
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x4ECF); g.pc = 0x5288; return;
            }
            0x4ECF => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4EDA;
                    return;
                }
                g.tick(8);
                g.pc = 0x4ED3;
                if g.should_yield() { return; }
                continue;
            }
            0x4ED3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4ED4 => {
                g.tick(16); g.push16(0x4ED7); g.pc = 0x516A; return;
            }
            0x4ED7 => {
                g.tick(16); g.push16(0x4EDA); g.pc = 0x3E6D; return;
            }
            0x4ED9 => {
                g.tick(8); g.a = 0x47;
                g.tick(12); g.a = g.read8(0xCF14);
                g.tick(8); g.alu_cp(0xD0);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EFA;
                    return;
                }
                g.tick(8);
                g.pc = 0x4EE2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_4eda(g: &mut Gb) {
    loop {
        match g.pc {
            0x4EDA => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCF14);
                g.tick(8); g.alu_cp(0xD0);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EFA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EE2;
                if g.should_yield() { return; }
                continue;
            }
            0x4EE2 => {
                g.tick(8); g.alu_cp(0xD1);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F11;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EE6;
                if g.should_yield() { return; }
                continue;
            }
            0x4EE6 => {
                g.tick(8); g.alu_cp(0xD2);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F28;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EEA;
                if g.should_yield() { return; }
                continue;
            }
            0x4EEA => {
                g.tick(8); g.alu_cp(0xD3);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F39;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EEE;
                if g.should_yield() { return; }
                continue;
            }
            0x4EEE => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_cp(0x40);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4F06;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EF3;
                if g.should_yield() { return; }
                continue;
            }
            0x4EF3 => {
                g.tick(12); g.a = g.read8(0xCF14);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F28;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EFA;
                if g.should_yield() { return; }
                continue;
            }
            0x4EFA => {
                g.tick(12); g.set_de(0x0028);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12); g.set_de(0x0100);
                g.tick(12); g.set_bc(0x0400);
                g.tick(12);
                g.pc = 0x4F46;
                if g.should_yield() { return; }
                continue;
            }
            0x4F06 => {
                g.tick(8); g.alu_cp(0x80);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4F1D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F0A;
                if g.should_yield() { return; }
                continue;
            }
            0x4F0A => {
                g.tick(12); g.a = g.read8(0xCF14);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F39;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F11;
                if g.should_yield() { return; }
                continue;
            }
            0x4F11 => {
                g.tick(12); g.set_de(0xFFD8);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12); g.set_de(0xFF00);
                g.tick(12); g.set_bc(0x0804);
                g.tick(12);
                g.pc = 0x4F46;
                if g.should_yield() { return; }
                continue;
            }
            0x4F1D => {
                g.tick(8); g.alu_cp(0xC0);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4F32;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F21;
                if g.should_yield() { return; }
                continue;
            }
            0x4F21 => {
                g.tick(12); g.a = g.read8(0xCF14);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F11;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F28;
                if g.should_yield() { return; }
                continue;
            }
            0x4F28 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(12); g.set_de(0x00FF);
                g.tick(12); g.set_bc(0x0208);
                g.tick(12);
                g.pc = 0x4F46;
                if g.should_yield() { return; }
                continue;
            }
            0x4F32 => {
                g.tick(12); g.a = g.read8(0xCF14);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EFA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F39;
                if g.should_yield() { return; }
                continue;
            }
            0x4F39 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.set_de(0x0001);
                g.tick(12); g.set_bc(0x010C);
                g.tick(12);
                g.pc = 0x4F46;
                if g.should_yield() { return; }
                continue;
            }
            0x4F43 => {
                g.tick(12); g.set_de(0x0000);
                g.pc = 0x4F46;
                if g.should_yield() { return; }
            }
            0x4F46 => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x4F4A); g.pc = 0x5337; return;
            }
            0x4F4A => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(16); g.push16(0x4F50); g.pc = 0x50D1; return;
            }
            0x4F50 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4F52;
                if g.should_yield() { return; }
                continue;
            }
            0x4F52 => {
                g.tick(16); g.push16(0x4F55); g.pc = 0x5349; return;
            }
            0x4F55 => {
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.write8(g.hl(), 0x10);
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(8); g.write8(g.hl(), 0x03);
                g.tick(16);
                g.pc = 0x50BA;
                return;
            }
            0x4F61 => {
                g.tick(16); g.push16(0x4F64); g.pc = 0x5274; return;
            }
            0x4F64 => {
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x03);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4F7B;
                if g.should_yield() { return; }
                continue;
            }
            0x4F7B => {
                g.tick(8); g.a = 0x06;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFE);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4F8C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F84;
                if g.should_yield() { return; }
                continue;
            }
            0x4F84 => {
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(8); g.write8(g.hl(), 0x01);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F8C => {
                g.tick(16); g.push16(0x4F8F); g.pc = 0x3E6D; return;
            }
            0x4F8F => {
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x08);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.a = g.read8(0xFFD3);
                g.tick(8); g.alu_and(0x7F);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.write8(g.hl(), 0x02);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4FA9 => {
                g.tick(8); g.h = 0xC2;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x06);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(8); g.alu_cp(0xFE);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4FBB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FB7;
                if g.should_yield() { return; }
                continue;
            }
            0x4FB7 => {
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(12);
                g.pc = 0x4FBE;
                if g.should_yield() { return; }
                continue;
            }
            0x4FBB => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FC5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FBE;
                if g.should_yield() { return; }
                continue;
            }
            0x4FBE => {
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.write8(g.hl(), 0x01);
                g.pc = 0x4FC5;
                if g.should_yield() { return; }
            }
            0x4FC5 => {
                g.tick(8); g.h = 0xC1;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x08);
                g.pc = 0x4FCB;
                if g.should_yield() { return; }
            }
            0x4FCB => {
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(16);
                g.pc = 0x50BA;
                return;
            }
            0x4FD1 => {
                g.tick(12); g.a = g.read8(0xD72C);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FC5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FD8;
                if g.should_yield() { return; }
                continue;
            }
            0x4FD8 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD529);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FE5;
                    return;
                }
                g.tick(8);
                g.pc = 0x4FE1;
                if g.should_yield() { return; }
                continue;
            }
            0x4FE1 => {
                g.tick(8); g.c = 0x00;
                g.tick(12);
                g.pc = 0x4FF7;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_4fe5(g: &mut Gb) {
    loop {
        match g.pc {
            0x4FE5 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FE9;
                if g.should_yield() { return; }
                continue;
            }
            0x4FE9 => {
                g.tick(8); g.c = 0x04;
                g.tick(12);
                g.pc = 0x4FF7;
                if g.should_yield() { return; }
                continue;
            }
            0x4FED => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FF5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FF1;
                if g.should_yield() { return; }
                continue;
            }
            0x4FF1 => {
                g.tick(8); g.c = 0x0C;
                g.tick(12);
                g.pc = 0x4FF7;
                if g.should_yield() { return; }
                continue;
            }
            0x4FF5 => {
                g.tick(8); g.c = 0x08;
                g.pc = 0x4FF7;
                if g.should_yield() { return; }
            }
            0x4FF7 => {
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x09);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x4FC5;
                return;
            }
            0x4FFF => {
                g.tick(8); g.write8(g.hl(), 0x01);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x02);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.a = 0x08;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5011); g.pc = 0x5012; return;
            }
            0x5011 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5012 => {
                g.tick(8); g.h = 0xC2;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(16); g.push16(0x5022); g.pc = 0x5033; return;
            }
            0x5022 => {
                g.tick(8); g.alu_sub(0x04);
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(16); g.push16(0x5030); g.pc = 0x5033; return;
            }
            0x5030 => {
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5033 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x503C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5035;
                if g.should_yield() { return; }
                continue;
            }
            0x5035 => {
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x503C => {
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x503F => {
                g.tick(8); g.a = 0x12;
                g.tick(16); g.push16(0x5044); g.pc = 0x3EB4; return;
            }
            0x5044 => {
                g.tick(8); g.a = g.read8(0xFFE5);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5091;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x504A;
                if g.should_yield() { return; }
                continue;
            }
            0x504A => {
                g.tick(8); g.h = 0xC2;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x06);
                g.pc = 0x5050;
                if g.should_yield() { return; }
            }
            0x5050 => {
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFE);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5078;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5056;
                if g.should_yield() { return; }
                continue;
            }
            0x5056 => {
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5069;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5062;
                if g.should_yield() { return; }
                continue;
            }
            0x5062 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5091;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5064;
                if g.should_yield() { return; }
                continue;
            }
            0x5064 => {
                g.tick(8); g.alu_add(0x08);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5091;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5069;
                if g.should_yield() { return; }
                continue;
            }
            0x5069 => {
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5078;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5071;
                if g.should_yield() { return; }
                continue;
            }
            0x5071 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5091;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5073;
                if g.should_yield() { return; }
                continue;
            }
            0x5073 => {
                g.tick(8); g.alu_add(0x09);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5091;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5078;
                if g.should_yield() { return; }
                continue;
            }
            0x5078 => {
                g.tick(16); g.push16(0x507B); g.pc = 0x516A; return;
            }
            0x507B => {
                g.tick(8); g.d = 0x60;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5091;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5081;
                if g.should_yield() { return; }
                continue;
            }
            0x5081 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5091;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5085;
                if g.should_yield() { return; }
                continue;
            }
            0x5085 => {
                g.tick(12); g.set_bc(0xFFEC);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5091;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x508D;
                if g.should_yield() { return; }
                continue;
            }
            0x508D => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x509D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5091;
                if g.should_yield() { return; }
                continue;
            }
            0x5091 => {
                g.tick(8); g.h = 0xC1;
                g.pc = 0x5093;
                if g.should_yield() { return; }
            }
            0x5092 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.pc = 0x5093;
                if g.should_yield() { return; }
            }
            0x5093 => {
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x02);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(12);
                g.pc = 0x50B9;
                return;
            }
            0x509D => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xCFC4);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50B9;
                    return;
                }
                g.tick(8);
                g.pc = 0x50A4;
                if g.should_yield() { return; }
                continue;
            }
            0x50A4 => {
                g.tick(16); g.push16(0x50A7); g.pc = 0x50BA; return;
            }
            0x50A6 => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x50A7;
                if g.should_yield() { return; }
            }
            0x50A7 => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x07);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD534);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                g.tick(8); g.a = 0x00;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50B7;
                    return;
                }
                g.tick(8);
                g.pc = 0x50B5;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_50b2(g: &mut Gb) {
    loop {
        match g.pc {
            0x50B2 => {
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50B7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50B5;
                if g.should_yield() { return; }
                continue;
            }
            0x50B5 => {
                g.tick(8); g.a = 0x80;
                g.pc = 0x50B7;
                if g.should_yield() { return; }
            }
            0x50B7 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.pc = 0x50B9;
                if g.should_yield() { return; }
            }
            0x50B9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x50BA => {
                g.tick(8); g.h = 0xC1;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x08);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF93);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x02);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x50D1 => {
                g.tick(8); g.h = 0xC2;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x06);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFE);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x50DF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50DD;
                if g.should_yield() { return; }
                continue;
            }
            0x50DD => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x50DF => {
                g.tick(16); g.push16(0x50E2); g.pc = 0x4AAA; return;
            }
            0x50E2 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x514C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50E4;
                if g.should_yield() { return; }
                continue;
            }
            0x50E4 => {
                g.tick(8); g.h = 0xC2;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x06);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x514C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50EF;
                if g.should_yield() { return; }
                continue;
            }
            0x50EF => {
                g.tick(8); g.h = 0xC1;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(8); g.alu_cp(0x80);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x514C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50FE;
                if g.should_yield() { return; }
                continue;
            }
            0x50FE => {
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(8); g.alu_cp(0x90);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x514C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5105;
                if g.should_yield() { return; }
                continue;
            }
            0x5105 => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xCFCA);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0xFF;
                g.pc = 0x510D;
                if g.should_yield() { return; }
            }
            0x510D => {
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16); g.push16(0x5113); g.pc = 0x4BF7; return;
            }
            0x5113 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.h = 0xC1;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x0C);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x514C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5124;
                if g.should_yield() { return; }
                continue;
            }
            0x5124 => {
                g.tick(8); g.h = 0xC2;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x02);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8);
                let v_t = g.d; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5135;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5130;
                if g.should_yield() { return; }
                continue;
            }
            0x5130 => {
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(8); g.alu_cp(0x05);
                g.tick(12);
                g.pc = 0x5139;
                if g.should_yield() { return; }
                continue;
            }
            0x5135 => {
                g.tick(8); g.alu_sub(0x01);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x514C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5139;
                if g.should_yield() { return; }
                continue;
            }
            0x5139 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_t = g.e; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5144;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x513F;
                if g.should_yield() { return; }
                continue;
            }
            0x513F => {
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(8); g.alu_cp(0x05);
                g.tick(12);
                g.pc = 0x5148;
                if g.should_yield() { return; }
                continue;
            }
            0x5144 => {
                g.tick(8); g.alu_sub(0x01);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x514C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5148;
                if g.should_yield() { return; }
                continue;
            }
            0x5148 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x514C => {
                g.tick(8); g.h = 0xC1;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.write8(g.hl(), 0x02);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x08);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(16); g.push16(0x5163); g.pc = 0x3E6D; return;
            }
            0x5163 => {
                g.tick(8); g.a = g.read8(0xFFD3);
                g.tick(8); g.alu_and(0x7F);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x516A => {
                g.tick(8); g.h = 0xC1;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_add(0x04);
                g.tick(8); g.alu_and(0xF8);
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8); g.alu_add(0x14);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5192 => {
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5197;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5196;
                if g.should_yield() { return; }
                continue;
            }
            0x5196 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x5197;
                if g.should_yield() { return; }
            }
            0x5197 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5199 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x519F;
                if g.should_yield() { return; }
                continue;
            }
            0x519F => {
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5209;
                    return;
                }
                g.tick(12);
                g.pc = 0x51A9;
                if g.should_yield() { return; }
                continue;
            }
            0x51A9 => {
                g.tick(12); g.set_hl(0xCC97);
                g.tick(12); g.a = g.read8(0xCD37);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x51B4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51B3;
                if g.should_yield() { return; }
                continue;
            }
            0x51B3 => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x51B4;
                if g.should_yield() { return; }
            }
            0x51B4 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x40);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51C2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51B9;
                if g.should_yield() { return; }
                continue;
            }
            0x51B9 => {
                g.tick(16); g.push16(0x51BC); g.pc = 0x5215; return;
            }
            0x51BC => {
                g.tick(8); g.c = 0x04;
                g.tick(8); g.a = 0xFE;
                g.tick(12);
                g.pc = 0x51EC;
                return;
            }
            0x51C2 => {
                g.tick(8); g.alu_cp(0x00);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51CF;
                    return;
                }
                g.tick(8);
                g.pc = 0x51C6;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_51c6(g: &mut Gb) {
    loop {
        match g.pc {
            0x51C6 => {
                g.tick(16); g.push16(0x51C9); g.pc = 0x5215; return;
            }
            0x51C9 => {
                g.tick(8); g.c = 0x00;
                g.tick(8); g.a = 0x02;
                g.tick(12);
                g.pc = 0x51EC;
                if g.should_yield() { return; }
                continue;
            }
            0x51CF => {
                g.tick(8); g.alu_cp(0x80);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51DC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51D3;
                if g.should_yield() { return; }
                continue;
            }
            0x51D3 => {
                g.tick(16); g.push16(0x51D6); g.pc = 0x521A; return;
            }
            0x51D6 => {
                g.tick(8); g.c = 0x08;
                g.tick(8); g.a = 0xFE;
                g.tick(12);
                g.pc = 0x51EC;
                if g.should_yield() { return; }
                continue;
            }
            0x51DC => {
                g.tick(8); g.alu_cp(0xC0);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51E9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51E0;
                if g.should_yield() { return; }
                continue;
            }
            0x51E0 => {
                g.tick(16); g.push16(0x51E3); g.pc = 0x521A; return;
            }
            0x51E3 => {
                g.tick(8); g.c = 0x0C;
                g.tick(8); g.a = 0x02;
                g.tick(12);
                g.pc = 0x51EC;
                if g.should_yield() { return; }
                continue;
            }
            0x51E9 => {
                g.tick(8); g.alu_cp(0xFF);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x51EC => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x09);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x51FA); g.pc = 0x5226; return;
            }
            0x51FA => {
                g.tick(12); g.set_hl(0xCF18);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x51FF;
                if g.should_yield() { return; }
                continue;
            }
            0x51FF => {
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xCF18, g.a);
                g.tick(12); g.set_hl(0xCD37);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5209 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD37, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xCF18, g.a);
                g.tick(16);
                g.pc = 0x5226;
                if g.should_yield() { return; }
                continue;
            }
            0x5215 => {
                g.tick(8); g.a = 0x04;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12);
                g.pc = 0x521D;
                if g.should_yield() { return; }
                continue;
            }
            0x521A => {
                g.tick(8); g.a = 0x06;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x521D;
                if g.should_yield() { return; }
            }
            0x521D => {
                g.tick(12); g.set_hl(0xC100);
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5226 => {
                g.tick(12); g.set_hl(0xC200);
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x0E);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0xC100);
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x09);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x00);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x524D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5240;
                if g.should_yield() { return; }
                continue;
            }
            0x5240 => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x524D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5244;
                if g.should_yield() { return; }
                continue;
            }
            0x5244 => {
                g.tick(8); g.alu_cp(0x08);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x524D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5248;
                if g.should_yield() { return; }
                continue;
            }
            0x5248 => {
                g.tick(8); g.alu_cp(0x0C);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x524D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x524C;
                if g.should_yield() { return; }
                continue;
            }
            0x524C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x524D => {
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.write8(0xFFE9, g.a);
                g.tick(16); g.push16(0x5254); g.pc = 0x5264; return;
            }
            0x5254 => {
                g.tick(12); g.set_hl(0xC100);
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x02);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.a = g.read8(0xFFE9);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFEA);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5264 => {
                g.tick(16); g.push16(0x5267); g.pc = 0x5274; return;
            }
            0x5267 => {
                g.tick(8); g.h = 0xC1;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x08);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.write8(0xFFEA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5274 => {
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x07);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.h = 0xC1;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5281;
                if g.should_yield() { return; }
                continue;
            }
            0x5281 => {
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5288 => {
                g.tick(8); g.alu_cp(0x05);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52AF;
                    return;
                }
                g.tick(8);
                g.pc = 0x528C;
                if g.should_yield() { return; }
                continue;
            }
            0x528C => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52AA;
                    return;
                }
                g.tick(8);
                g.pc = 0x5290;
                if g.should_yield() { return; }
                continue;
            }
            0x5290 => {
                g.tick(8); g.alu_cp(0x06);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52B4;
                    return;
                }
                g.tick(8);
                g.pc = 0x5294;
                if g.should_yield() { return; }
                continue;
            }
            0x5294 => {
                g.tick(8); g.alu_cp(0x07);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52B9;
                    return;
                }
                g.tick(8);
                g.pc = 0x5298;
                if g.should_yield() { return; }
                continue;
            }
            0x5298 => {
                g.tick(8); g.alu_cp(0x11);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52C3;
                    return;
                }
                g.tick(8);
                g.pc = 0x529C;
                if g.should_yield() { return; }
                continue;
            }
            0x529C => {
                g.tick(8); g.alu_cp(0x12);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52BE;
                    return;
                }
                g.tick(8);
                g.pc = 0x52A0;
                if g.should_yield() { return; }
                continue;
            }
            0x52A0 => {
                g.tick(8); g.alu_cp(0x13);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52C8;
                    return;
                }
                g.tick(8);
                g.pc = 0x52A4;
                if g.should_yield() { return; }
                continue;
            }
            0x52A4 => {
                g.tick(8); g.alu_cp(0x14);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52CD;
                    return;
                }
                g.tick(8);
                g.pc = 0x52A8;
                if g.should_yield() { return; }
                continue;
            }
            0x52A8 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_52aa(g: &mut Gb) {
    loop {
        match g.pc {
            0x52AA => {
                g.tick(16); g.push16(0x52AD); g.pc = 0x531F; return;
            }
            0x52AD => {
                g.tick(12);
                g.pc = 0x52E6;
                if g.should_yield() { return; }
                continue;
            }
            0x52AF => {
                g.tick(16); g.push16(0x52B2); g.pc = 0x5325; return;
            }
            0x52B2 => {
                g.tick(12);
                g.pc = 0x52E6;
                if g.should_yield() { return; }
                continue;
            }
            0x52B4 => {
                g.tick(16); g.push16(0x52B7); g.pc = 0x5331; return;
            }
            0x52B7 => {
                g.tick(12);
                g.pc = 0x52E6;
                if g.should_yield() { return; }
                continue;
            }
            0x52B9 => {
                g.tick(16); g.push16(0x52BC); g.pc = 0x532B; return;
            }
            0x52BC => {
                g.tick(12);
                g.pc = 0x52E6;
                if g.should_yield() { return; }
                continue;
            }
            0x52BE => {
                g.tick(16); g.push16(0x52C1); g.pc = 0x531F; return;
            }
            0x52C1 => {
                g.tick(12);
                g.pc = 0x52FA;
                if g.should_yield() { return; }
                continue;
            }
            0x52C3 => {
                g.tick(16); g.push16(0x52C6); g.pc = 0x5325; return;
            }
            0x52C6 => {
                g.tick(12);
                g.pc = 0x52FA;
                if g.should_yield() { return; }
                continue;
            }
            0x52C8 => {
                g.tick(16); g.push16(0x52CB); g.pc = 0x5331; return;
            }
            0x52CB => {
                g.tick(12);
                g.pc = 0x52FA;
                if g.should_yield() { return; }
                continue;
            }
            0x52CD => {
                g.tick(16); g.push16(0x52D0); g.pc = 0x532B; return;
            }
            0x52D0 => {
                g.tick(12);
                g.pc = 0x52FA;
                if g.should_yield() { return; }
                continue;
            }
            0x52E6 => {
                g.tick(16); g.push16(0x52E9); g.pc = 0x5337; return;
            }
            0x52E9 => {
                g.tick(16); g.push16(0x52EC); g.pc = 0x5349; return;
            }
            0x52EC => {
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.write8(g.hl(), 0x08);
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(8); g.write8(g.hl(), 0x04);
                g.tick(16); g.push16(0x52F8); g.pc = 0x50BA; return;
            }
            0x52F8 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x52FA => {
                g.tick(16); g.push16(0x52FD); g.pc = 0x5337; return;
            }
            0x52FD => {
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.write8(g.hl(), 0x08);
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(8); g.write8(g.hl(), 0x03);
                g.tick(16); g.push16(0x5309); g.pc = 0x50BA; return;
            }
            0x5309 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x531F => {
                g.tick(12); g.set_de(0x0100);
                g.tick(8); g.c = 0x00;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5325 => {
                g.tick(12); g.set_de(0xFF00);
                g.tick(8); g.c = 0x04;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x532B => {
                g.tick(12); g.set_de(0x0001);
                g.tick(8); g.c = 0x0C;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5331 => {
                g.tick(12); g.set_de(0x00FF);
                g.tick(8); g.c = 0x08;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5337 => {
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x09);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.h = 0xC1;
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x03);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5349 => {
                g.tick(8); g.h = 0xC2;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5357 => {
                g.tick(16); g.push16(0x535A); g.pc = 0x5274; return;
            }
            0x535A => {
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x03);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.h = 0xC1;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.h = 0xC2;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5374;
                if g.should_yield() { return; }
                continue;
            }
            0x5374 => {
                g.tick(8); g.a = 0x06;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFE);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5386;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x537D;
                if g.should_yield() { return; }
                continue;
            }
            0x537D => {
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.h = 0xC1;
                g.tick(8); g.write8(g.hl(), 0x01);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5386 => {
                g.tick(16); g.push16(0x5389); g.pc = 0x3E6D; return;
            }
            0x5389 => {
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x08);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.h = 0xC2;
                g.tick(8); g.a = g.read8(0xFFD3);
                g.tick(8); g.alu_and(0x7F);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.write8(g.hl(), 0x02);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x53A5 => {
                g.tick(8); g.c = 0x50;
                g.tick(16); g.push16(0x53AA); g.pc = 0x372F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_53aa(g: &mut Gb) {
    loop {
        match g.pc {
            0x53AA => {
                g.tick(16); g.push16(0x53AD); g.pc = 0x16DD; return;
            }
            0x53AD => {
                g.tick(16); g.push16(0x53B0); g.pc = 0x231C; return;
            }
            0x53B0 => {
                g.tick(16); g.push16(0x53B3); g.pc = 0x3683; return;
            }
            0x53B3 => {
                g.tick(16); g.push16(0x53B6); g.pc = 0x36C3; return;
            }
            0x53B6 => {
                g.tick(16); g.push16(0x53B9); g.pc = 0x5B9A; return;
            }
            0x53B9 => {
                g.tick(12); g.set_hl(0xC443);
                g.tick(12); g.set_bc(0x020C);
                g.tick(16); g.push16(0x53C2); g.pc = 0x5B67; return;
            }
            0x53C2 => {
                g.tick(12); g.set_hl(0xC46C);
                g.pc = 0x53C5;
                if g.should_yield() { return; }
            }
            0x53C5 => {
                g.tick(12); g.set_de(0x55A9);
                g.tick(16); g.push16(0x53CB); g.pc = 0x1723; return;
            }
            0x53CA => {
                g.tick(4); g.op_rla();
                g.pc = 0x53CB;
                if g.should_yield() { return; }
            }
            0x53CB => {
                g.tick(12); g.set_hl(0xD073);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x50);
                g.pc = 0x53D2;
                if g.should_yield() { return; }
            }
            0x53D2 => {
                g.tick(12); g.set_hl(0xD151);
                g.tick(8); g.a = 0xFD;
                g.tick(8); g.b = 0x06;
                g.pc = 0x53D9;
                if g.should_yield() { return; }
            }
            0x53D9 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53D9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53DD;
                if g.should_yield() { return; }
                continue;
            }
            0x53DD => {
                g.tick(12); g.set_hl(0xD140);
                g.tick(8); g.a = 0xFD;
                g.tick(8); g.b = 0x07;
                g.pc = 0x53E4;
                if g.should_yield() { return; }
            }
            0x53E4 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53E4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53E8;
                if g.should_yield() { return; }
                continue;
            }
            0x53E8 => {
                g.tick(8); g.b = 0x0A;
                g.pc = 0x53EA;
                if g.should_yield() { return; }
            }
            0x53EA => {
                g.tick(16); g.push16(0x53ED); g.pc = 0x3E6D; return;
            }
            0x53ED => {
                g.tick(8); g.alu_cp(0xFD);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x53EA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53F1;
                if g.should_yield() { return; }
                continue;
            }
            0x53F1 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53EA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53F5;
                if g.should_yield() { return; }
                continue;
            }
            0x53F5 => {
                g.tick(12); g.set_hl(0xC508);
                g.tick(8); g.a = 0xFD;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.b = 0xC8;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x5400;
                if g.should_yield() { return; }
            }
            0x5400 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5400;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5404;
                if g.should_yield() { return; }
                continue;
            }
            0x5404 => {
                g.tick(12); g.set_hl(0xD886);
                g.tick(12); g.set_bc(0x01A9);
                g.pc = 0x540A;
                if g.should_yield() { return; }
            }
            0x540A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x540A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5411;
                if g.should_yield() { return; }
                continue;
            }
            0x5411 => {
                g.tick(12); g.set_hl(0xD169);
                g.tick(12); g.set_de(0xC512);
                g.tick(12); g.set_bc(0x0000);
                g.pc = 0x541A;
                if g.should_yield() { return; }
            }
            0x541A => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0xFD);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5436;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5420;
                if g.should_yield() { return; }
                continue;
            }
            0x5420 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5429;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5424;
                if g.should_yield() { return; }
                continue;
            }
            0x5424 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x0D);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x543F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5429;
                if g.should_yield() { return; }
                continue;
            }
            0x5429 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFE);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x541A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x542F;
                if g.should_yield() { return; }
                continue;
            }
            0x542F => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(12);
                g.pc = 0x541A;
                if g.should_yield() { return; }
                continue;
            }
            0x5436 => {
                g.tick(8); g.a = 0xFF;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.set_bc(0x0100);
                g.tick(12);
                g.pc = 0x541A;
                if g.should_yield() { return; }
                continue;
            }
            0x543F => {
                g.tick(8); g.a = 0xFF;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(16); g.push16(0x5445); g.pc = 0x20DB; return;
            }
            0x5445 => {
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x545F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x544B;
                if g.should_yield() { return; }
                continue;
            }
            0x544B => {
                g.tick(16); g.push16(0x544E); g.pc = 0x3DDB; return;
            }
            0x544E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFAC, g.a);
                g.tick(8); g.a = 0x81;
                g.tick(8); g.write8(0xFF02, g.a);
                g.tick(16); g.push16(0x5458); g.pc = 0x1E64; return;
            }
            0x5458 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFAC, g.a);
                g.tick(8); g.a = 0x81;
                g.tick(8); g.write8(0xFF02, g.a);
                g.pc = 0x545F;
                if g.should_yield() { return; }
            }
            0x545F => {
                g.tick(16); g.push16(0x5462); g.pc = 0x3DDB; return;
            }
            0x5462 => {
                g.tick(16); g.push16(0x5465); g.pc = 0x2233; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_5465(g: &mut Gb) {
    loop {
        match g.pc {
            0x5465 => {
                g.tick(8); g.a = 0x08;
                g.tick(8); g.write8(0xFFFF, g.a);
                g.tick(12); g.set_hl(0xD140);
                g.tick(12); g.set_de(0xCD81);
                g.tick(12); g.set_bc(0x0011);
                g.tick(16); g.push16(0x5475); g.pc = 0x1FCB; return;
            }
            0x5475 => {
                g.tick(8); g.a = 0xFE;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.set_hl(0xD151);
                g.tick(12); g.set_de(0xD892);
                g.tick(12); g.set_bc(0x01A8);
                g.tick(16); g.push16(0x5484); g.pc = 0x1FCB; return;
            }
            0x5484 => {
                g.tick(8); g.a = 0xFE;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.set_hl(0xC508);
                g.tick(12); g.set_de(0xC5D0);
                g.tick(12); g.set_bc(0x00C8);
                g.tick(16); g.push16(0x5493); g.pc = 0x1FCB; return;
            }
            0x5493 => {
                g.tick(8); g.a = 0x0D;
                g.tick(8); g.write8(0xFFFF, g.a);
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54BC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x549D;
                if g.should_yield() { return; }
                continue;
            }
            0x549D => {
                g.tick(12); g.set_hl(0xCD81);
                g.pc = 0x54A0;
                if g.should_yield() { return; }
            }
            0x54A0 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54A0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54A4;
                if g.should_yield() { return; }
                continue;
            }
            0x54A4 => {
                g.tick(8); g.alu_cp(0xFD);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54A0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54A8;
                if g.should_yield() { return; }
                continue;
            }
            0x54A8 => {
                g.tick(8); g.alu_cp(0xFE);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54A0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54AC;
                if g.should_yield() { return; }
                continue;
            }
            0x54AC => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(12); g.set_de(0xD147);
                g.tick(8); g.c = 0x0A;
                g.pc = 0x54B2;
                if g.should_yield() { return; }
            }
            0x54B2 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFE);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54B2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54B7;
                if g.should_yield() { return; }
                continue;
            }
            0x54B7 => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54B2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54BC;
                if g.should_yield() { return; }
                continue;
            }
            0x54BC => {
                g.tick(12); g.set_hl(0xD895);
                g.pc = 0x54BF;
                if g.should_yield() { return; }
            }
            0x54BF => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54BF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54C3;
                if g.should_yield() { return; }
                continue;
            }
            0x54C3 => {
                g.tick(8); g.alu_cp(0xFD);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54BF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54C7;
                if g.should_yield() { return; }
                continue;
            }
            0x54C7 => {
                g.tick(8); g.alu_cp(0xFE);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54BF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54CB;
                if g.should_yield() { return; }
                continue;
            }
            0x54CB => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(12); g.set_de(0xD886);
                g.tick(8); g.c = 0x0B;
                g.pc = 0x54D1;
                if g.should_yield() { return; }
            }
            0x54D1 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFE);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54D1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54D6;
                if g.should_yield() { return; }
                continue;
            }
            0x54D6 => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54D1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54DB;
                if g.should_yield() { return; }
                continue;
            }
            0x54DB => {
                g.tick(12); g.set_de(0xD89B);
                g.tick(12); g.set_bc(0x0194);
                g.pc = 0x54E1;
                if g.should_yield() { return; }
            }
            0x54E1 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFE);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54E1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54E6;
                if g.should_yield() { return; }
                continue;
            }
            0x54E6 => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54E1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54ED;
                if g.should_yield() { return; }
                continue;
            }
            0x54ED => {
                g.tick(12); g.set_de(0xC508);
                g.tick(12); g.set_hl(0xD16A);
                g.tick(8); g.c = 0x02;
                g.pc = 0x54F5;
                if g.should_yield() { return; }
            }
            0x54F5 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54F5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54FA;
                if g.should_yield() { return; }
                continue;
            }
            0x54FA => {
                g.tick(8); g.alu_cp(0xFD);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54F5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54FE;
                if g.should_yield() { return; }
                continue;
            }
            0x54FE => {
                g.tick(8); g.alu_cp(0xFE);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54F5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5502;
                if g.should_yield() { return; }
                continue;
            }
            0x5502 => {
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5514;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5506;
                if g.should_yield() { return; }
                continue;
            }
            0x5506 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.a = 0xFE;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x54F5;
                if g.should_yield() { return; }
                continue;
            }
            0x5514 => {
                g.tick(12); g.set_hl(0xD266);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54F5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x551A;
                if g.should_yield() { return; }
                continue;
            }
            0x551A => {
                g.tick(12); g.set_de(0xC5D0);
                g.tick(12); g.set_hl(0xD8A3);
                g.tick(8); g.c = 0x02;
                g.pc = 0x5522;
                if g.should_yield() { return; }
            }
            0x5522 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5522;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5527;
                if g.should_yield() { return; }
                continue;
            }
            0x5527 => {
                g.tick(8); g.alu_cp(0xFD);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5522;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x552B;
                if g.should_yield() { return; }
                continue;
            }
            0x552B => {
                g.tick(8); g.alu_cp(0xFE);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5522;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x552F;
                if g.should_yield() { return; }
                continue;
            }
            0x552F => {
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5541;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5533;
                if g.should_yield() { return; }
                continue;
            }
            0x5533 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.a = 0xFE;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x5522;
                if g.should_yield() { return; }
                continue;
            }
            0x5541 => {
                g.tick(12); g.set_hl(0xD99F);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5522;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5547;
                if g.should_yield() { return; }
                continue;
            }
            0x5547 => {
                g.tick(8); g.a = 0xAB;
                g.tick(12); g.write8(0xCF8C, g.a);
                g.tick(8); g.a = 0xD9;
                g.tick(12); g.write8(0xCF8D, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC38, g.a);
                g.tick(16); g.push16(0x5558); g.pc = 0x2233; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

