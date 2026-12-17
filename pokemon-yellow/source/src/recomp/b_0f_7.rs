// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x0F (part 7).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_0f_783a(g: &mut Gb) {
    loop {
        match g.pc {
            0x783A => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x783C;
                if g.should_yield() { return; }
                continue;
            }
            0x783C => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x7841); g.pc = 0x79AA; return;
            }
            0x7840 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.pc = 0x7841;
                if g.should_yield() { return; }
            }
            0x7841 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7842 => {
                g.tick(12); g.set_hl(0x64D8);
                g.tick(8); g.b = 0x3D;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x784A => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(12); g.set_de(0xCFD2);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.pc = 0x7852;
                if g.should_yield() { return; }
            }
            0x7852 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.b = 0xAE;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x785F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7857;
                if g.should_yield() { return; }
                continue;
            }
            0x7857 => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(12); g.set_de(0xCFCC);
                g.tick(8); g.b = 0xAF;
                g.pc = 0x785F;
                if g.should_yield() { return; }
            }
            0x785F => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x10; g.write8(g.hl(), v_t);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.alu_cp(0x2B);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x786B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7867;
                if g.should_yield() { return; }
                continue;
            }
            0x7867 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.b = 0x64;
                g.pc = 0x786B;
                if g.should_yield() { return; }
            }
            0x7868 => {
                g.tick(8); g.alu_or(0x06);
                g.tick(4);
                g.pc = 0x786B;
                if g.should_yield() { return; }
            }
            0x786B => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x5B);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7874;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7870;
                if g.should_yield() { return; }
                continue;
            }
            0x7870 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.b = 0xC0;
                g.pc = 0x7874;
                if g.should_yield() { return; }
            }
            0x7874 => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.push16(g.hl());
                g.pc = 0x7878;
                if g.should_yield() { return; }
            }
            0x7878 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                g.tick(12); g.set_hl(0x5816);
                g.tick(8); g.b = 0x1E;
                if !g.flag_z() {
                    g.tick(16); g.push16(0x7883); g.pc = 0x3E84; return;
                }
                g.tick(12);
                g.pc = 0x7883;
                if g.should_yield() { return; }
                continue;
            }
            0x7883 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x788D); g.pc = 0x7B94; return;
            }
            0x788D => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                g.tick(12); g.set_hl(0x58B2);
                g.tick(8); g.b = 0x1E;
                if !g.flag_z() {
                    g.tick(16); g.push16(0x7898); g.pc = 0x3E84; return;
                }
                g.tick(12);
                g.pc = 0x7898;
                if g.should_yield() { return; }
                continue;
            }
            0x7898 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); g.a = g.read8(g.de());
                g.pc = 0x789A;
                if g.should_yield() { return; }
            }
            0x789A => {
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(12); g.set_hl(0x78A3);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x78A8 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x0D);
                g.tick(12); g.set_hl(0x78D4);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x78D3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x78B2;
                if g.should_yield() { return; }
                continue;
            }
            0x78B2 => {
                g.tick(8); g.alu_cp(0x4C);
                g.tick(12); g.set_hl(0x78D9);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x78D3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x78B9;
                if g.should_yield() { return; }
                continue;
            }
            0x78B9 => {
                g.tick(8); g.alu_cp(0x82);
                g.tick(12); g.set_hl(0x78DE);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x78D3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x78C0;
                if g.should_yield() { return; }
                continue;
            }
            0x78C0 => {
                g.tick(8); g.alu_cp(0x8F);
                g.tick(12); g.set_hl(0x78E3);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x78D3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x78C7;
                if g.should_yield() { return; }
                continue;
            }
            0x78C7 => {
                g.tick(8); g.alu_cp(0x13);
                g.tick(12); g.set_hl(0x78E8);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x78D3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x78CE;
                if g.should_yield() { return; }
                continue;
            }
            0x78CE => {
                g.tick(8); g.alu_cp(0x5B);
                g.tick(12); g.set_hl(0x78ED);
                g.pc = 0x78D3;
                if g.should_yield() { return; }
            }
            0x78D3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x78F2 => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(12); g.set_de(0xD069);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7903;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x78FD;
                if g.should_yield() { return; }
                continue;
            }
            0x78FD => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(12); g.set_de(0xD06E);
                g.pc = 0x7903;
                if g.should_yield() { return; }
            }
            0x7903 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7906;
                if g.should_yield() { return; }
                continue;
            }
            0x7906 => {
                g.tick(16); g.push16(0x7909); g.pc = 0x79AA; return;
            }
            0x7909 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x790E); g.pc = 0x7027; return;
            }
            0x790E => {
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7919;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7914;
                if g.should_yield() { return; }
                continue;
            }
            0x7914 => {
                g.tick(16); g.push16(0x7917); g.pc = 0x7027; return;
            }
            0x7917 => {
                g.tick(8); g.alu_and(0x03);
                g.pc = 0x7919;
                if g.should_yield() { return; }
            }
            0x7919 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x791C => {
                g.tick(12); g.set_hl(0x64AC);
                g.tick(8); g.b = 0x3D;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_7924(g: &mut Gb) {
    loop {
        match g.pc {
            0x7924 => {
                g.tick(12); g.set_hl(0x6288);
                g.tick(8); g.b = 0x3D;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x792C => {
                g.tick(12); g.set_hl(0x78F6);
                g.tick(8); g.b = 0x04;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x7934 => {
                g.tick(16); g.push16(0x7937); g.pc = 0x7027; return;
            }
            0x7937 => {
                g.tick(8); g.alu_cp(0x19);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x793A;
                if g.should_yield() { return; }
                continue;
            }
            0x793A => {
                g.tick(12);
                g.pc = 0x794A;
                if g.should_yield() { return; }
                continue;
            }
            0x793C => {
                g.tick(16); g.push16(0x793F); g.pc = 0x7B54; return;
            }
            0x793F => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7981;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7941;
                if g.should_yield() { return; }
                continue;
            }
            0x7941 => {
                g.tick(16); g.push16(0x7944); g.pc = 0x66F1; return;
            }
            0x7944 => {
                g.tick(12); g.a = g.read8(0xD05E);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7981;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x794A;
                if g.should_yield() { return; }
                continue;
            }
            0x794A => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0xD066);
                g.tick(12); g.set_bc(0xD06F);
                g.tick(12); g.a = g.read8(0xCFD2);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7961;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7958;
                if g.should_yield() { return; }
                continue;
            }
            0x7958 => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(12); g.set_bc(0xD06A);
                g.tick(12); g.a = g.read8(0xCFCC);
                g.pc = 0x7961;
                if g.should_yield() { return; }
            }
            0x7961 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7981;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7965;
                if g.should_yield() { return; }
                continue;
            }
            0x7965 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x796B); g.pc = 0x7027; return;
            }
            0x796B => {
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.alu_cp(0x4C);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x7976); g.pc = 0x7B64; return;
                }
                g.tick(12);
                g.pc = 0x7976;
                if g.should_yield() { return; }
                continue;
            }
            0x7976 => {
                g.tick(12); g.set_hl(0x797C);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x7981 => {
                g.tick(8); g.alu_cp(0x4C);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7984;
                if g.should_yield() { return; }
                continue;
            }
            0x7984 => {
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x7989); g.pc = 0x372F; return;
            }
            0x7989 => {
                g.tick(16);
                g.pc = 0x7B29;
                return;
            }
            0x798C => {
                g.tick(12); g.set_hl(0x6562);
                g.tick(8); g.b = 0x3D;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x7994 => {
                g.tick(12); g.set_hl(0x7C31);
                g.pc = 0x7997;
                if g.should_yield() { return; }
            }
            0x7997 => {
                g.tick(8); g.b = 0x05;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x799C => {
                g.tick(12); g.set_hl(0xD062);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x79A7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x79A4;
                if g.should_yield() { return; }
                continue;
            }
            0x79A4 => {
                g.tick(12); g.set_hl(0xD067);
                g.pc = 0x79A7;
                if g.should_yield() { return; }
            }
            0x79A7 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x79AA => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD067);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x79B6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x79B3;
                if g.should_yield() { return; }
                continue;
            }
            0x79B3 => {
                g.tick(12); g.set_hl(0xD062);
                g.pc = 0x79B6;
                if g.should_yield() { return; }
            }
            0x79B6 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x79BA => {
                g.tick(12); g.set_hl(0xD062);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x79C5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x79C2;
                if g.should_yield() { return; }
                continue;
            }
            0x79C2 => {
                g.tick(12); g.set_hl(0xD067);
                g.pc = 0x79C5;
                if g.should_yield() { return; }
            }
            0x79C5 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x79C8 => {
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x79CD); g.pc = 0x372F; return;
            }
            0x79CD => {
                g.tick(16); g.push16(0x79D0); g.pc = 0x66F1; return;
            }
            0x79D0 => {
                g.tick(12); g.a = g.read8(0xD05E);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A4F;
                    return;
                }
                g.tick(8);
                g.pc = 0x79D6;
                if g.should_yield() { return; }
                continue;
            }
            0x79D6 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0xD01B);
                g.tick(12); g.a = g.read8(0xD061);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x79EE;
                    return;
                }
                g.tick(8);
                g.pc = 0x79E1;
                if g.should_yield() { return; }
                continue;
            }
            0x79E1 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A15;
                    return;
                }
                g.tick(8);
                g.pc = 0x79E8;
                if g.should_yield() { return; }
                continue;
            }
            0x79E8 => {
                g.tick(12); g.set_hl(0xCFEC);
                g.tick(12); g.a = g.read8(0xD066);
                g.pc = 0x79EE;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_79ee(g: &mut Gb) {
    loop {
        match g.pc {
            0x79EE => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A4F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x79F2;
                if g.should_yield() { return; }
                continue;
            }
            0x79F2 => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x79F6); g.pc = 0x7027; return;
            }
            0x79F6 => {
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x79F2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A01;
                if g.should_yield() { return; }
                continue;
            }
            0x7A01 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0xD01B);
                g.tick(12); g.a = g.read8(0xCC2E);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A3A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A0D;
                if g.should_yield() { return; }
                continue;
            }
            0x7A0D => {
                g.tick(12); g.set_hl(0xCFEC);
                g.tick(12); g.a = g.read8(0xCCE2);
                g.tick(12);
                g.pc = 0x7A3A;
                if g.should_yield() { return; }
                continue;
            }
            0x7A15 => {
                g.tick(12); g.a = g.read8(0xD066);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A4F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A1C;
                if g.should_yield() { return; }
                continue;
            }
            0x7A1C => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCCDB, g.a);
                g.tick(16); g.push16(0x7A28); g.pc = 0x5320; return;
            }
            0x7A28 => {
                g.tick(16); g.push16(0x7A2B); g.pc = 0x371B; return;
            }
            0x7A2B => {
                g.tick(12); g.set_hl(0xCFEC);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.set_hl(0xD01B);
                g.pc = 0x7A3A;
                if g.should_yield() { return; }
            }
            0x7A3A => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x7A46); g.pc = 0x2F4D; return;
            }
            0x7A46 => {
                g.tick(16); g.push16(0x7A49); g.pc = 0x7B83; return;
            }
            0x7A49 => {
                g.tick(12); g.set_hl(0x7A52);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x7A4F => {
                g.tick(16);
                g.pc = 0x7B2E;
                return;
            }
            0x7A57 => {
                g.tick(12); g.set_hl(0x7DBA);
                g.tick(8); g.b = 0x0A;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x7A5F => {
                g.tick(16); g.push16(0x7A62); g.pc = 0x7B83; return;
            }
            0x7A62 => {
                g.tick(16);
                g.pc = 0x7B1E;
                return;
            }
            0x7A65 => {
                g.tick(16); g.push16(0x7A68); g.pc = 0x66F1; return;
            }
            0x7A68 => {
                g.tick(12); g.a = g.read8(0xD05E);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7AE1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A6E;
                if g.should_yield() { return; }
                continue;
            }
            0x7A6E => {
                g.tick(12); g.set_de(0xD071);
                g.tick(12); g.set_hl(0xCFEC);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A7F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A79;
                if g.should_yield() { return; }
                continue;
            }
            0x7A79 => {
                g.tick(12); g.set_de(0xD06C);
                g.tick(12); g.set_hl(0xD01B);
                g.pc = 0x7A7F;
                if g.should_yield() { return; }
            }
            0x7A7F => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7AE1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A83;
                if g.should_yield() { return; }
                continue;
            }
            0x7A83 => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x7A87); g.pc = 0x7027; return;
            }
            0x7A87 => {
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A83;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A92;
                if g.should_yield() { return; }
                continue;
            }
            0x7A92 => {
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0xD02C);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7AAA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A9E;
                if g.should_yield() { return; }
                continue;
            }
            0x7A9E => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7ABC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7AA6;
                if g.should_yield() { return; }
                continue;
            }
            0x7AA6 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCFFD);
                g.pc = 0x7AAA;
                if g.should_yield() { return; }
            }
            0x7AAA => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(8); g.alu_and(0x3F);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7AE0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7AB6;
                if g.should_yield() { return; }
                continue;
            }
            0x7AB6 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A83;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7ABC;
                if g.should_yield() { return; }
                continue;
            }
            0x7ABC => {
                g.tick(16); g.push16(0x7ABF); g.pc = 0x7027; return;
            }
            0x7ABF => {
                g.tick(8); g.alu_and(0x07);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(8);
                let v_r = g.cb_swap(g.c); g.c = v_r;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(16); g.push16(0x7ACA); g.pc = 0x7B64; return;
            }
            0x7ACA => {
                g.tick(12); g.set_hl(0xCCEE);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7AD3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7AD2;
                if g.should_yield() { return; }
                continue;
            }
            0x7AD2 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x7AD3;
                if g.should_yield() { return; }
            }
            0x7AD3 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x7ADA); g.pc = 0x2F4D; return;
            }
            0x7ADA => {
                g.tick(12); g.set_hl(0x7AE4);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x7AE0 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x7AE1;
                if g.should_yield() { return; }
            }
            0x7AE1 => {
                g.tick(16);
                g.pc = 0x7B2E;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_7ae9(g: &mut Gb) {
    loop {
        match g.pc {
            0x7AE9 => {
                g.tick(12); g.set_hl(0x6511);
                g.tick(8); g.b = 0x3D;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x7AF1 => {
                g.tick(12); g.set_hl(0x796D);
                g.tick(8); g.b = 0x04;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x7AF9 => {
                g.tick(12); g.set_hl(0x79A4);
                g.tick(8); g.b = 0x04;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x7B01 => {
                g.tick(12); g.set_hl(0x62BA);
                g.tick(8); g.b = 0x3D;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x7B09 => {
                g.tick(12); g.set_hl(0x637F);
                g.tick(8); g.b = 0x3D;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x7B11 => {
                g.tick(12); g.set_hl(0x645D);
                g.tick(8); g.b = 0x3D;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x7B1E => {
                g.tick(12); g.set_hl(0x7B24);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x7B29 => {
                g.tick(12); g.a = g.read8(0xCCF4);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7B2E;
                if g.should_yield() { return; }
                continue;
            }
            0x7B2E => {
                g.tick(12); g.set_hl(0x7B34);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x7B39 => {
                g.tick(12); g.set_hl(0x7B3F);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x7B49 => {
                g.tick(12); g.set_hl(0x7B4F);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x7B54 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD067);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7B60;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7B5D;
                if g.should_yield() { return; }
                continue;
            }
            0x7B5D => {
                g.tick(12); g.set_hl(0xD062);
                g.pc = 0x7B60;
                if g.should_yield() { return; }
            }
            0x7B60 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(4, v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7B64 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.a = g.read8(0xCFD1);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7B6F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7B6C;
                if g.should_yield() { return; }
                continue;
            }
            0x7B6C => {
                g.tick(12); g.a = g.read8(0xCFCB);
                g.pc = 0x7B6F;
                if g.should_yield() { return; }
            }
            0x7B6F => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7B71;
                if g.should_yield() { return; }
                continue;
            }
            0x7B71 => {
                g.tick(12); g.write8(0xD07B, g.a);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = 0x06;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7B7D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7B7B;
                if g.should_yield() { return; }
                continue;
            }
            0x7B7B => {
                g.tick(8); g.a = 0x03;
                g.pc = 0x7B7D;
                if g.should_yield() { return; }
            }
            0x7B7D => {
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(16);
                g.pc = 0x7B97;
                if g.should_yield() { return; }
                continue;
            }
            0x7B83 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.a = g.read8(0xCFD1);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7B92;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7B8F;
                if g.should_yield() { return; }
                continue;
            }
            0x7B8F => {
                g.tick(12); g.a = g.read8(0xCFCB);
                g.pc = 0x7B92;
                if g.should_yield() { return; }
            }
            0x7B92 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7B94;
                if g.should_yield() { return; }
                continue;
            }
            0x7B94 => {
                g.tick(12); g.write8(0xD07B, g.a);
                g.pc = 0x7B97;
                if g.should_yield() { return; }
            }
            0x7B97 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.a = 0x08;
                g.tick(16); g.push16(0x7B9F); g.pc = 0x3EB4; return;
            }
            0x7B9F => {
                g.tick(12); g.set_hl(0x4E98);
                g.tick(8); g.b = 0x1E;
                g.tick(16); g.push16(0x7BA7); g.pc = 0x3E84; return;
            }
            0x7BA7 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7CA1 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x8000;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

