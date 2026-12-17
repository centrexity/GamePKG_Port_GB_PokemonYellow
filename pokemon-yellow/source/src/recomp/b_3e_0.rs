// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x3E (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_3e_582d(g: &mut Gb) {
    loop {
        match g.pc {
            0x582D => {
                g.tick(8); g.a = g.read8(0xFFFF);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF0F, g.a);
                g.tick(8); g.a = 0x0F;
                g.tick(8); g.write8(0xFFFF, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(8); g.write8(0xFF41, g.a);
                g.tick(16); g.push16(0x583E); g.pc = 0x5F0D; return;
            }
            0x583E => {
                g.tick(16); g.push16(0x5841); g.pc = 0x1E64; return;
            }
            0x5841 => {
                g.tick(12); g.a = g.read8(0xC634);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x586E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5848;
                if g.should_yield() { return; }
                continue;
            }
            0x5848 => {
                g.tick(16); g.push16(0x584B); g.pc = 0x381E; return;
            }
            0x584B => {
                g.tick(8); g.a = g.read8(0xFFB3);
                g.tick(8); g.alu_and(0x0B);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x586E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5851;
                if g.should_yield() { return; }
                continue;
            }
            0x5851 => {
                g.tick(16); g.push16(0x5854); g.pc = 0x58FC; return;
            }
            0x5854 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xC5BD, g.a);
                g.tick(16); g.push16(0x585C); g.pc = 0x7B65; return;
            }
            0x585C => {
                g.tick(12); g.a = g.read8(0xC634);
                g.tick(8); g.alu_cp(0x07);
                if g.flag_z() {
                    g.tick(16); g.push16(0x5864); g.pc = 0x58A2; return;
                }
                g.tick(12);
                g.pc = 0x5864;
                if g.should_yield() { return; }
                continue;
            }
            0x5864 => {
                g.tick(8); g.alu_cp(0x0B);
                if g.flag_z() {
                    g.tick(16); g.push16(0x5869); g.pc = 0x58CB; return;
                }
                g.tick(12);
                g.pc = 0x5869;
                if g.should_yield() { return; }
                continue;
            }
            0x5869 => {
                g.tick(16); g.push16(0x586C); g.pc = 0x1E64; return;
            }
            0x586C => {
                g.tick(12);
                g.pc = 0x5841;
                if g.should_yield() { return; }
                continue;
            }
            0x586E => {
                g.tick(16); g.push16(0x5871); g.pc = 0x5FC9; return;
            }
            0x5871 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFF4, g.a);
                g.tick(16); g.push16(0x5877); g.pc = 0x1E64; return;
            }
            0x5877 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF0F, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFFF, g.a);
                g.tick(8); g.a = 0x90;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(16); g.push16(0x5884); g.pc = 0x7B5A; return;
            }
            0x5884 => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x0168);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x588E); g.pc = 0x5FB3; return;
            }
            0x588E => {
                g.tick(16); g.push16(0x5891); g.pc = 0x5FBE; return;
            }
            0x5891 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x5898); g.pc = 0x1E64; return;
            }
            0x5898 => {
                g.tick(16); g.push16(0x589B); g.pc = 0x1E64; return;
            }
            0x589B => {
                g.tick(16); g.push16(0x589E); g.pc = 0x1E64; return;
            }
            0x589E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58A2 => {
                g.tick(12); g.a = g.read8(0xC323);
                g.tick(8); g.alu_or(0x01);
                g.tick(12); g.write8(0xC323, g.a);
                g.tick(12); g.a = g.read8(0xC33B);
                g.tick(8); g.alu_or(0x01);
                g.tick(12); g.write8(0xC33B, g.a);
                g.tick(12); g.a = g.read8(0xC343);
                g.tick(8); g.alu_or(0x01);
                g.tick(12); g.write8(0xC343, g.a);
                g.tick(12); g.a = g.read8(0xC34B);
                g.tick(8); g.alu_or(0x01);
                g.tick(12); g.write8(0xC34B, g.a);
                g.tick(12); g.a = g.read8(0xC34F);
                g.tick(8); g.alu_or(0x01);
                g.tick(12); g.write8(0xC34F, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58CB => {
                g.tick(12); g.a = g.read8(0xC34B);
                g.tick(8); g.alu_or(0x01);
                g.tick(12); g.write8(0xC34B, g.a);
                g.tick(12); g.a = g.read8(0xC34F);
                g.tick(8); g.alu_or(0x01);
                g.tick(12); g.write8(0xC34F, g.a);
                g.tick(12); g.a = g.read8(0xC353);
                g.tick(8); g.alu_or(0x01);
                g.tick(12); g.write8(0xC353, g.a);
                g.tick(12); g.a = g.read8(0xC367);
                g.tick(8); g.alu_or(0x01);
                g.tick(12); g.write8(0xC367, g.a);
                g.tick(12); g.a = g.read8(0xC36B);
                g.tick(8); g.alu_or(0x01);
                g.tick(12); g.write8(0xC36B, g.a);
                g.tick(12); g.a = g.read8(0xC373);
                g.tick(8); g.alu_or(0x01);
                g.tick(12); g.write8(0xC373, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58FC => {
                g.tick(12); g.a = g.read8(0xC634);
                g.tick(12); g.set_hl(0x5906);
                g.tick(16); g.push16(0x5905); g.pc = 0x606E; return;
            }
            0x5905 => {
                g.tick(4); g.pc = g.hl(); return;
            }
            0x592A => {
                g.tick(12); g.set_hl(0xC634);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x592F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFF4, g.a);
                g.tick(12); g.set_de(0x5858);
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x593A); g.pc = 0x5E1D; return;
            }
            0x593A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(8); g.write8(0xFFAF, g.a);
                g.tick(8); g.a = 0x90;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(8); g.a = 0xE4;
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(8); g.a = 0xC4;
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x5950); g.pc = 0x3021; return;
            }
            0x5950 => {
                g.tick(16); g.push16(0x5953); g.pc = 0x3040; return;
            }
            0x5953 => {
                g.tick(16); g.push16(0x5956); g.pc = 0x3061; return;
            }
            0x5956 => {
                g.tick(8); g.a = 0x82;
                g.tick(12); g.write8(0xC635, g.a);
                g.tick(16); g.push16(0x595E); g.pc = 0x592A; return;
            }
            0x595E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x595F => {
                g.tick(16); g.push16(0x5962); g.pc = 0x5E41; return;
            }
            0x5962 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5963;
                if g.should_yield() { return; }
                continue;
            }
            0x5963 => {
                g.tick(16); g.push16(0x5966); g.pc = 0x5E29; return;
            }
            0x5966 => {
                g.tick(16); g.push16(0x5969); g.pc = 0x592A; return;
            }
            0x5969 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3e_596a(g: &mut Gb) {
    loop {
        match g.pc {
            0x596A => {
                g.tick(16); g.push16(0x596D); g.pc = 0x5E80; return;
            }
            0x596D => {
                g.tick(8); g.c = 0x08;
                g.tick(16); g.push16(0x5972); g.pc = 0x21E5; return;
            }
            0x5972 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFF4, g.a);
                g.tick(12); g.set_hl(0x9800);
                g.tick(12); g.set_bc(0x0400);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x597F); g.pc = 0x5FB3; return;
            }
            0x597F => {
                g.tick(16); g.push16(0x5982); g.pc = 0x5996; return;
            }
            0x5982 => {
                g.tick(12); g.set_de(0x58B8);
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x598A); g.pc = 0x59D2; return;
            }
            0x598A => {
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x598F); g.pc = 0x5E9A; return;
            }
            0x598F => {
                g.tick(16); g.push16(0x5992); g.pc = 0x5E35; return;
            }
            0x5992 => {
                g.tick(16); g.push16(0x5995); g.pc = 0x592A; return;
            }
            0x5995 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5996 => {
                g.tick(12); g.set_hl(0x98D4);
                g.tick(12); g.set_de(0x0020);
                g.tick(8); g.b = 0x06;
                g.tick(8); g.a = 0x90;
                g.pc = 0x59A0;
                if g.should_yield() { return; }
            }
            0x59A0 => {
                g.tick(8); g.c = 0x06;
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.hl());
                g.pc = 0x59A4;
                if g.should_yield() { return; }
            }
            0x59A4 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59A4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59A9;
                if g.should_yield() { return; }
                continue;
            }
            0x59A9 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.alu_add(0x10);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59A0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59B1;
                if g.should_yield() { return; }
                continue;
            }
            0x59B1 => {
                g.tick(8); g.a = g.read8(0xFFFE);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59D1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59B6;
                if g.should_yield() { return; }
                continue;
            }
            0x59B6 => {
                g.tick(12); g.set_hl(0x98D4);
                g.tick(12); g.set_de(0x0020);
                g.tick(8); g.b = 0x06;
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF4F, g.a);
                g.pc = 0x59C2;
                if g.should_yield() { return; }
            }
            0x59C2 => {
                g.tick(8); g.c = 0x06;
                g.tick(8); g.push16(g.hl());
                g.pc = 0x59C5;
                if g.should_yield() { return; }
            }
            0x59C5 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59C5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59C9;
                if g.should_yield() { return; }
                continue;
            }
            0x59C9 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59C2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59CE;
                if g.should_yield() { return; }
                continue;
            }
            0x59CE => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF4F, g.a);
                g.pc = 0x59D1;
                if g.should_yield() { return; }
            }
            0x59D1 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59D2 => {
                g.tick(12); g.set_hl(0x59F0);
                g.tick(8); g.a = 0x08;
                g.pc = 0x59D7;
                if g.should_yield() { return; }
            }
            0x59D7 => {
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x08;
                g.tick(16); g.push16(0x59E4); g.pc = 0x7B93; return;
            }
            0x59E4 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.set_hl(0x000B);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59D7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59EF;
                if g.should_yield() { return; }
                continue;
            }
            0x59EF => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A08 => {
                g.tick(16); g.push16(0x5A0B); g.pc = 0x5E41; return;
            }
            0x5A0B => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5A17;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5A0D;
                if g.should_yield() { return; }
                continue;
            }
            0x5A0D => {
                g.tick(8); g.a = g.read8(0xFFAE);
                g.tick(8); g.alu_cp(0x68);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5A12;
                if g.should_yield() { return; }
                continue;
            }
            0x5A12 => {
                g.tick(8); g.alu_add(0x04);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A17 => {
                g.tick(16); g.push16(0x5A1A); g.pc = 0x7BEF; return;
            }
            0x5A1A => {
                g.tick(16); g.push16(0x5A1D); g.pc = 0x592A; return;
            }
            0x5A1D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A1E => {
                g.tick(16); g.push16(0x5A21); g.pc = 0x5E80; return;
            }
            0x5A21 => {
                g.tick(8); g.c = 0x05;
                g.tick(16); g.push16(0x5A26); g.pc = 0x21E5; return;
            }
            0x5A26 => {
                g.tick(8); g.a = g.read8(0xFFFE);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A47;
                    return;
                }
                g.tick(8);
                g.pc = 0x5A2B;
                if g.should_yield() { return; }
                continue;
            }
            0x5A2B => {
                g.tick(12); g.set_hl(0x98D4);
                g.tick(12); g.set_de(0x0020);
                g.tick(8); g.b = 0x06;
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF4F, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x5A38;
                if g.should_yield() { return; }
            }
            0x5A38 => {
                g.tick(8); g.c = 0x06;
                g.tick(8); g.push16(g.hl());
                g.pc = 0x5A3B;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3e_5a3b(g: &mut Gb) {
    loop {
        match g.pc {
            0x5A3B => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A3B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5A3F;
                if g.should_yield() { return; }
                continue;
            }
            0x5A3F => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A38;
                    return;
                }
                g.tick(8);
                g.pc = 0x5A44;
                if g.should_yield() { return; }
                continue;
            }
            0x5A44 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF4F, g.a);
                g.pc = 0x5A47;
                if g.should_yield() { return; }
            }
            0x5A47 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFF4, g.a);
                g.tick(16); g.push16(0x5A4D); g.pc = 0x5E5F; return;
            }
            0x5A4D => {
                g.tick(12); g.set_de(0x5858);
                g.tick(8); g.a = 0x02;
                g.tick(16); g.push16(0x5A55); g.pc = 0x5E1D; return;
            }
            0x5A55 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x5A59); g.pc = 0x5E9A; return;
            }
            0x5A59 => {
                g.tick(16); g.push16(0x5A5C); g.pc = 0x5E35; return;
            }
            0x5A5C => {
                g.tick(16); g.push16(0x5A5F); g.pc = 0x592A; return;
            }
            0x5A5F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A60 => {
                g.tick(16); g.push16(0x5A63); g.pc = 0x5E41; return;
            }
            0x5A63 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5A64;
                if g.should_yield() { return; }
                continue;
            }
            0x5A64 => {
                g.tick(16); g.push16(0x5A67); g.pc = 0x5E29; return;
            }
            0x5A67 => {
                g.tick(16); g.push16(0x5A6A); g.pc = 0x592A; return;
            }
            0x5A6A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A6B => {
                g.tick(16); g.push16(0x5A6E); g.pc = 0x5E80; return;
            }
            0x5A6E => {
                g.tick(8); g.c = 0x05;
                g.tick(16); g.push16(0x5A73); g.pc = 0x21E5; return;
            }
            0x5A73 => {
                g.tick(8); g.a = 0x42;
                g.tick(8); g.write8(0xFFF4, g.a);
                g.tick(16); g.push16(0x5A7A); g.pc = 0x5EC4; return;
            }
            0x5A7A => {
                g.tick(12); g.set_hl(0x9800);
                g.tick(12); g.set_bc(0x0060);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x5A84); g.pc = 0x5FB3; return;
            }
            0x5A84 => {
                g.tick(12); g.set_hl(0x9860);
                g.tick(8); g.c = 0x10;
                g.tick(8); g.a = 0x20;
                g.pc = 0x5A8B;
                if g.should_yield() { return; }
            }
            0x5A8B => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A8B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5A92;
                if g.should_yield() { return; }
                continue;
            }
            0x5A92 => {
                g.tick(12); g.set_hl(0x9880);
                g.tick(12); g.set_bc(0x0300);
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x5A9D); g.pc = 0x5FB3; return;
            }
            0x5A9D => {
                g.tick(12); g.set_de(0x40F8);
                g.tick(8); g.a = 0x05;
                g.tick(16); g.push16(0x5AA5); g.pc = 0x5E1D; return;
            }
            0x5AA5 => {
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x5AAA); g.pc = 0x5E9A; return;
            }
            0x5AAA => {
                g.tick(16); g.push16(0x5AAD); g.pc = 0x5E3B; return;
            }
            0x5AAD => {
                g.tick(16); g.push16(0x5AB0); g.pc = 0x592A; return;
            }
            0x5AB0 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5AB1 => {
                g.tick(16); g.push16(0x5AB4); g.pc = 0x5E41; return;
            }
            0x5AB4 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5AD1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5AB6;
                if g.should_yield() { return; }
                continue;
            }
            0x5AB6 => {
                g.tick(12); g.set_hl(0xFFAE);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(12); g.set_hl(0xC800);
                g.tick(12); g.set_de(0xC801);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8); g.c = 0xFF;
                g.pc = 0x5AC5;
                if g.should_yield() { return; }
            }
            0x5AC5 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5AC5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5ACB;
                if g.should_yield() { return; }
                continue;
            }
            0x5ACB => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5AD0); g.pc = 0x5EF8; return;
            }
            0x5AD0 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5AD1 => {
                g.tick(16); g.push16(0x5AD4); g.pc = 0x5E29; return;
            }
            0x5AD4 => {
                g.tick(16); g.push16(0x5AD7); g.pc = 0x592A; return;
            }
            0x5AD7 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5AD8 => {
                g.tick(16); g.push16(0x5ADB); g.pc = 0x5E80; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3e_5adb(g: &mut Gb) {
    loop {
        match g.pc {
            0x5ADB => {
                g.tick(8); g.c = 0x05;
                g.tick(16); g.push16(0x5AE0); g.pc = 0x21E5; return;
            }
            0x5AE0 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFF4, g.a);
                g.tick(16); g.push16(0x5AE6); g.pc = 0x5E5F; return;
            }
            0x5AE6 => {
                g.tick(12); g.set_de(0x5858);
                g.tick(8); g.a = 0x03;
                g.tick(16); g.push16(0x5AEE); g.pc = 0x5E1D; return;
            }
            0x5AEE => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x5AF2); g.pc = 0x5E9A; return;
            }
            0x5AF2 => {
                g.tick(16); g.push16(0x5AF5); g.pc = 0x5E35; return;
            }
            0x5AF5 => {
                g.tick(16); g.push16(0x5AF8); g.pc = 0x592A; return;
            }
            0x5AF8 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5AF9 => {
                g.tick(16); g.push16(0x5AFC); g.pc = 0x5E41; return;
            }
            0x5AFC => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5AFD;
                if g.should_yield() { return; }
                continue;
            }
            0x5AFD => {
                g.tick(16); g.push16(0x5B00); g.pc = 0x5E29; return;
            }
            0x5B00 => {
                g.tick(16); g.push16(0x5B03); g.pc = 0x592A; return;
            }
            0x5B03 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B04 => {
                g.tick(16); g.push16(0x5B07); g.pc = 0x5E80; return;
            }
            0x5B07 => {
                g.tick(8); g.c = 0x05;
                g.tick(16); g.push16(0x5B0C); g.pc = 0x21E5; return;
            }
            0x5B0C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFF4, g.a);
                g.tick(12); g.set_hl(0x9800);
                g.tick(12); g.set_bc(0x0400);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x5B19); g.pc = 0x5FB3; return;
            }
            0x5B19 => {
                g.tick(12); g.set_hl(0x9800);
                g.tick(12); g.set_bc(0x0100);
                g.tick(8); g.a = 0x02;
                g.tick(16); g.push16(0x5B24); g.pc = 0x5FB3; return;
            }
            0x5B24 => {
                g.tick(12); g.set_hl(0x9900);
                g.tick(12); g.set_de(0x5B6E);
                g.tick(12); g.set_bc(0x0614);
                g.tick(16); g.push16(0x5B30); g.pc = 0x5B5C; return;
            }
            0x5B30 => {
                g.tick(12); g.set_hl(0x988C);
                g.tick(12); g.set_de(0x5BE6);
                g.tick(12); g.set_bc(0x0304);
                g.tick(16); g.push16(0x5B3C); g.pc = 0x5B5C; return;
            }
            0x5B3C => {
                g.tick(12); g.set_hl(0x98E3);
                g.tick(12); g.set_de(0x5BF2);
                g.tick(12); g.set_bc(0x0202);
                g.tick(16); g.push16(0x5B48); g.pc = 0x5B5C; return;
            }
            0x5B48 => {
                g.tick(12); g.set_de(0x9858);
                g.tick(8); g.a = 0x06;
                g.tick(16); g.push16(0x5B50); g.pc = 0x5E1D; return;
            }
            0x5B50 => {
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x5B55); g.pc = 0x5E9A; return;
            }
            0x5B55 => {
                g.tick(16); g.push16(0x5B58); g.pc = 0x5E35; return;
            }
            0x5B58 => {
                g.tick(16); g.push16(0x5B5B); g.pc = 0x592A; return;
            }
            0x5B5B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B5C => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.pc = 0x5B5E;
                if g.should_yield() { return; }
            }
            0x5B5E => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B5E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B64;
                if g.should_yield() { return; }
                continue;
            }
            0x5B64 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0020);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B5C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B6D;
                if g.should_yield() { return; }
                continue;
            }
            0x5B6D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5BF6 => {
                g.tick(16); g.push16(0x5BF9); g.pc = 0x5E41; return;
            }
            0x5BF9 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5C25;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BFB;
                if g.should_yield() { return; }
                continue;
            }
            0x5BFB => {
                g.tick(12); g.a = g.read8(0xC635);
                g.tick(8); g.alu_and(0x07);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5C01;
                if g.should_yield() { return; }
                continue;
            }
            0x5C01 => {
                g.tick(12); g.a = g.read8(0xC635);
                g.tick(8); g.alu_and(0x08);
                g.tick(8);
                let v_r = g.cb_sla(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_sla(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_sla(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x5C2C);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.write8(0xFFC7, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.write8(0xFFC8, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFC9, g.a);
                g.tick(8); g.a = 0x96;
                g.tick(8); g.write8(0xFFCA, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(8); g.write8(0xFFC6, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5C25 => {
                g.tick(16); g.push16(0x5C28); g.pc = 0x5E29; return;
            }
            0x5C28 => {
                g.tick(16); g.push16(0x5C2B); g.pc = 0x592A; return;
            }
            0x5C2B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5CAC => {
                g.tick(16); g.push16(0x5CAF); g.pc = 0x5E80; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3e_5caf(g: &mut Gb) {
    loop {
        match g.pc {
            0x5CAF => {
                g.tick(8); g.c = 0x05;
                g.tick(16); g.push16(0x5CB4); g.pc = 0x21E5; return;
            }
            0x5CB4 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFF4, g.a);
                g.tick(12); g.set_hl(0x9800);
                g.tick(12); g.set_bc(0x0080);
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x5CC2); g.pc = 0x5FB3; return;
            }
            0x5CC2 => {
                g.tick(12); g.set_hl(0x9880);
                g.tick(12); g.set_bc(0x0140);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x5CCC); g.pc = 0x5FB3; return;
            }
            0x5CCC => {
                g.tick(12); g.set_hl(0x99C0);
                g.tick(12); g.set_bc(0x0080);
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x5CD7); g.pc = 0x5FB3; return;
            }
            0x5CD7 => {
                g.tick(12); g.set_hl(0x98C5);
                g.tick(12); g.set_de(0x0020);
                g.tick(8); g.a = 0x04;
                g.tick(8); g.b = 0x08;
                g.pc = 0x5CE1;
                if g.should_yield() { return; }
            }
            0x5CE1 => {
                g.tick(8); g.c = 0x0C;
                g.tick(8); g.push16(g.hl());
                g.pc = 0x5CE4;
                if g.should_yield() { return; }
            }
            0x5CE4 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5CE4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5CE9;
                if g.should_yield() { return; }
                continue;
            }
            0x5CE9 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5CE1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5CF0;
                if g.should_yield() { return; }
                continue;
            }
            0x5CF0 => {
                g.tick(12); g.set_hl(0x98C4);
                g.tick(8); g.write8(g.hl(), 0x03);
                g.tick(12); g.set_hl(0x98E4);
                g.tick(8); g.write8(g.hl(), 0x74);
                g.tick(12); g.set_hl(0x99A5);
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(12); g.set_de(0x6058);
                g.tick(8); g.a = 0x09;
                g.tick(16); g.push16(0x5D07); g.pc = 0x5E1D; return;
            }
            0x5D07 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x5D0B); g.pc = 0x5E9A; return;
            }
            0x5D0B => {
                g.tick(16); g.push16(0x5D0E); g.pc = 0x5E35; return;
            }
            0x5D0E => {
                g.tick(16); g.push16(0x5D11); g.pc = 0x592A; return;
            }
            0x5D11 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D12 => {
                g.tick(16); g.push16(0x5D15); g.pc = 0x5E41; return;
            }
            0x5D15 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5D16;
                if g.should_yield() { return; }
                continue;
            }
            0x5D16 => {
                g.tick(12); g.set_de(0x6858);
                g.tick(8); g.a = 0x0A;
                g.tick(16); g.push16(0x5D1E); g.pc = 0x7B93; return;
            }
            0x5D1E => {
                g.tick(16); g.push16(0x5D21); g.pc = 0x592A; return;
            }
            0x5D21 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D22 => {
                g.tick(12); g.set_de(0x5DD6);
                g.tick(16); g.push16(0x5D28); g.pc = 0x5E4D; return;
            }
            0x5D28 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5D3C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D2A;
                if g.should_yield() { return; }
                continue;
            }
            0x5D2A => {
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(8); g.alu_and(0xF0);
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x5D35); g.pc = 0x3021; return;
            }
            0x5D35 => {
                g.tick(16); g.push16(0x5D38); g.pc = 0x3040; return;
            }
            0x5D38 => {
                g.tick(16); g.push16(0x5D3B); g.pc = 0x3061; return;
            }
            0x5D3B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D3C => {
                g.tick(16); g.push16(0x5D3F); g.pc = 0x7BEF; return;
            }
            0x5D3F => {
                g.tick(16); g.push16(0x5D42); g.pc = 0x5FBE; return;
            }
            0x5D42 => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x0050);
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x5D4D); g.pc = 0x5FB3; return;
            }
            0x5D4D => {
                g.tick(12); g.set_hl(0xC3F0);
                g.tick(12); g.set_bc(0x00C8);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x5D57); g.pc = 0x5FB3; return;
            }
            0x5D57 => {
                g.tick(12); g.set_hl(0xC4B8);
                g.tick(12); g.set_bc(0x0050);
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x5D62); g.pc = 0x5FB3; return;
            }
            0x5D62 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x5D69); g.pc = 0x1E64; return;
            }
            0x5D69 => {
                g.tick(16); g.push16(0x5D6C); g.pc = 0x1E64; return;
            }
            0x5D6C => {
                g.tick(16); g.push16(0x5D6F); g.pc = 0x1E64; return;
            }
            0x5D6F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.a = 0xE4;
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x5D7B); g.pc = 0x3021; return;
            }
            0x5D7B => {
                g.tick(16); g.push16(0x5D7E); g.pc = 0x3040; return;
            }
            0x5D7E => {
                g.tick(12); g.set_de(0x5858);
                g.tick(8); g.a = 0x07;
                g.tick(16); g.push16(0x5D86); g.pc = 0x5E1D; return;
            }
            0x5D86 => {
                g.tick(16); g.push16(0x5D89); g.pc = 0x592A; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3e_5d89(g: &mut Gb) {
    loop {
        match g.pc {
            0x5D89 => {
                g.tick(8); g.a = 0x28;
                g.tick(12); g.write8(0xC635, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D8F => {
                g.tick(16); g.push16(0x5D92); g.pc = 0x5E41; return;
            }
            0x5D92 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5DAD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D94;
                if g.should_yield() { return; }
                continue;
            }
            0x5D94 => {
                g.tick(12); g.a = g.read8(0xC635);
                g.tick(8); g.alu_and(0x03);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5D9A;
                if g.should_yield() { return; }
                continue;
            }
            0x5D9A => {
                g.tick(8); g.a = g.read8(0xFF48);
                g.tick(8); g.alu_xor(0xFF);
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(8); g.a = g.read8(0xFF47);
                g.tick(8); g.alu_xor(0x03);
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x5DA9); g.pc = 0x3021; return;
            }
            0x5DA9 => {
                g.tick(16); g.push16(0x5DAC); g.pc = 0x3040; return;
            }
            0x5DAC => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5DAD => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFF4, g.a);
                g.tick(8); g.a = 0xE4;
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(16); g.push16(0x5DB9); g.pc = 0x3021; return;
            }
            0x5DB9 => {
                g.tick(16); g.push16(0x5DBC); g.pc = 0x3040; return;
            }
            0x5DBC => {
                g.tick(16); g.push16(0x5DBF); g.pc = 0x592A; return;
            }
            0x5DBF => {
                g.tick(12); g.set_de(0x5E0A);
                g.tick(16); g.push16(0x5DC5); g.pc = 0x5E4D; return;
            }
            0x5DC5 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5DD2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5DC7;
                if g.should_yield() { return; }
                continue;
            }
            0x5DC7 => {
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x5DCE); g.pc = 0x3021; return;
            }
            0x5DCE => {
                g.tick(16); g.push16(0x5DD1); g.pc = 0x3040; return;
            }
            0x5DD1 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5DD2 => {
                g.tick(16); g.push16(0x5DD5); g.pc = 0x592A; return;
            }
            0x5DD5 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E12 => {
                g.tick(8); g.c = 0x40;
                g.tick(16); g.push16(0x5E17); g.pc = 0x372F; return;
            }
            0x5E17 => {
                g.tick(12); g.set_hl(0xC634);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E1D => {
                g.tick(16); g.push16(0x5E20); g.pc = 0x7B93; return;
            }
            0x5E20 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xC636, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xC637, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E29 => {
                g.tick(12); g.a = g.read8(0xC636);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xC637);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16); g.push16(0x5E34); g.pc = 0x7BE8; return;
            }
            0x5E34 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E35 => {
                g.tick(8); g.a = 0x80;
                g.tick(12); g.write8(0xC635, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E3B => {
                g.tick(8); g.a = 0x58;
                g.tick(12); g.write8(0xC635, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E41 => {
                g.tick(12); g.set_hl(0xC635);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E4B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E48;
                if g.should_yield() { return; }
                continue;
            }
            0x5E48 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E4B => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E4D => {
                g.tick(12); g.set_hl(0xC635);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.h = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E5D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E5B;
                if g.should_yield() { return; }
                continue;
            }
            0x5E5B => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E5D => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E5F => {
                g.tick(12); g.set_hl(0x9800);
                g.tick(12); g.set_bc(0x0080);
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x5E6A); g.pc = 0x5FB3; return;
            }
            0x5E6A => {
                g.tick(12); g.set_hl(0x9880);
                g.tick(12); g.set_bc(0x0140);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x5E74); g.pc = 0x5FB3; return;
            }
            0x5E74 => {
                g.tick(12); g.set_hl(0x99C0);
                g.tick(12); g.set_bc(0x0080);
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x5E7F); g.pc = 0x5FB3; return;
            }
            0x5E7F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E80 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x5E8A); g.pc = 0x3021; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3e_5e8a(g: &mut Gb) {
    loop {
        match g.pc {
            0x5E8A => {
                g.tick(16); g.push16(0x5E8D); g.pc = 0x3040; return;
            }
            0x5E8D => {
                g.tick(16); g.push16(0x5E90); g.pc = 0x3061; return;
            }
            0x5E90 => {
                g.tick(16); g.push16(0x5E93); g.pc = 0x1E64; return;
            }
            0x5E93 => {
                g.tick(16); g.push16(0x5E96); g.pc = 0x1E64; return;
            }
            0x5E96 => {
                g.tick(16); g.push16(0x5E99); g.pc = 0x0061; return;
            }
            0x5E99 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E9A => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0x60AD);
                g.tick(8); g.b = 0x1C;
                g.tick(16); g.push16(0x5EA3); g.pc = 0x3E84; return;
            }
            0x5EA3 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(8); g.write8(0xFFAF, g.a);
                g.tick(8); g.a = 0x90;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(8); g.a = 0xE3;
                g.tick(8); g.write8(0xFF40, g.a);
                g.tick(8); g.a = 0xE4;
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(8); g.a = 0xE0;
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x5EBD); g.pc = 0x3021; return;
            }
            0x5EBD => {
                g.tick(16); g.push16(0x5EC0); g.pc = 0x3040; return;
            }
            0x5EC0 => {
                g.tick(16); g.push16(0x5EC3); g.pc = 0x3061; return;
            }
            0x5EC3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EC4 => {
                g.tick(12); g.set_de(0xC800);
                g.tick(8); g.a = 0x08;
                g.pc = 0x5EC9;
                if g.should_yield() { return; }
            }
            0x5EC9 => {
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_hl(0x5ED8);
                g.tick(12); g.set_bc(0x0020);
                g.tick(16); g.push16(0x5ED3); g.pc = 0x5FAA; return;
            }
            0x5ED3 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EC9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5ED7;
                if g.should_yield() { return; }
                continue;
            }
            0x5ED7 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EF8 => {
                g.tick(8); g.a = 0x10;
                g.tick(8); g.write8(0xFFC7, g.a);
                g.tick(8); g.a = 0xC8;
                g.tick(8); g.write8(0xFFC8, g.a);
                g.tick(8); g.a = 0x10;
                g.tick(8); g.write8(0xFFC9, g.a);
                g.tick(8); g.a = 0xC7;
                g.tick(8); g.write8(0xFFCA, g.a);
                g.tick(8); g.a = 0x07;
                g.tick(8); g.write8(0xFFC6, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F0D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(8); g.write8(0xFFAF, g.a);
                g.tick(8); g.write8(0xFFBC, g.a);
                g.tick(8); g.a = 0x98;
                g.tick(8); g.write8(0xFFBD, g.a);
                g.tick(16); g.push16(0x5F1D); g.pc = 0x5F9E; return;
            }
            0x5F1D => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x0168);
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x5F28); g.pc = 0x5FB3; return;
            }
            0x5F28 => {
                g.tick(12); g.set_hl(0xC3F0);
                g.tick(12); g.set_bc(0x00C8);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x5F32); g.pc = 0x5FB3; return;
            }
            0x5F32 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x5F39); g.pc = 0x1E64; return;
            }
            0x5F39 => {
                g.tick(16); g.push16(0x5F3C); g.pc = 0x1E64; return;
            }
            0x5F3C => {
                g.tick(16); g.push16(0x5F3F); g.pc = 0x1E64; return;
            }
            0x5F3F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_de(0x6B5A);
                g.tick(12); g.set_hl(0x8000);
                g.tick(12); g.set_bc(0x3EFF);
                g.tick(16); g.push16(0x5F4E); g.pc = 0x15FE; return;
            }
            0x5F4E => {
                g.tick(12); g.set_de(0x635A);
                g.tick(12); g.set_hl(0x9000);
                g.tick(12); g.set_bc(0x3E80);
                g.tick(16); g.push16(0x5F5A); g.pc = 0x15FE; return;
            }
            0x5F5A => {
                g.tick(16); g.push16(0x5F5D); g.pc = 0x7B5A; return;
            }
            0x5F5D => {
                g.tick(16); g.push16(0x5F60); g.pc = 0x5F75; return;
            }
            0x5F60 => {
                g.tick(8); g.b = 0x08;
                g.tick(16); g.push16(0x5F65); g.pc = 0x3E05; return;
            }
            0x5F65 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xC634);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xDC;
                g.tick(8); g.c = 0x1F;
                g.tick(16); g.push16(0x5F74); g.pc = 0x2211; return;
            }
            0x5F74 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F75 => {
                g.tick(8); g.a = 0xDA;
                g.tick(12); g.write8(0xC5C0, g.a);
                g.tick(8); g.a = 0x5F;
                g.tick(12); g.write8(0xC5C1, g.a);
                g.tick(8); g.a = 0xFB;
                g.tick(12); g.write8(0xC5C4, g.a);
                g.tick(8); g.a = 0x5F;
                g.tick(12); g.write8(0xC5C5, g.a);
                g.tick(8); g.a = 0x3D;
                g.tick(12); g.write8(0xC5C6, g.a);
                g.tick(8); g.a = 0x61;
                g.tick(12); g.write8(0xC5C7, g.a);
                g.tick(8); g.a = 0xEA;
                g.tick(12); g.write8(0xC5C2, g.a);
                g.tick(8); g.a = 0x60;
                g.tick(12); g.write8(0xC5C3, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F9E => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x0168);
                g.tick(8); g.a = 0x7F;
                g.tick(16); g.push16(0x5FA9); g.pc = 0x5FB3; return;
            }
            0x5FA9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5FAA => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FAA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FB2;
                if g.should_yield() { return; }
                continue;
            }
            0x5FB2 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5FB3 => {
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.pc = 0x5FB5;
                if g.should_yield() { return; }
            }
            0x5FB5 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FB5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FBC;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3e_5fbc(g: &mut Gb) {
    loop {
        match g.pc {
            0x5FBC => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5FBE => {
                g.tick(12); g.set_hl(0xC300);
                g.tick(12); g.set_bc(0x00A0);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x5FC8); g.pc = 0x5FB3; return;
            }
            0x5FC8 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5FC9 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x5FD3); g.pc = 0x3021; return;
            }
            0x5FD3 => {
                g.tick(16); g.push16(0x5FD6); g.pc = 0x3040; return;
            }
            0x5FD6 => {
                g.tick(16); g.push16(0x5FD9); g.pc = 0x3061; return;
            }
            0x5FD9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6007 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6008 => {
                g.tick(12); g.set_hl(0x0004);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x58);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6010;
                if g.should_yield() { return; }
                continue;
            }
            0x6010 => {
                g.tick(8); g.alu_sub(0x04);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6014 => {
                g.tick(12); g.set_hl(0x0004);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x58);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6020;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x601D;
                if g.should_yield() { return; }
                continue;
            }
            0x601D => {
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x6020;
                if g.should_yield() { return; }
            }
            0x6020 => {
                g.tick(12); g.set_hl(0x0005);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_cp(0x58);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6027;
                if g.should_yield() { return; }
                continue;
            }
            0x6027 => {
                g.tick(8); g.alu_add(0x01);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x602B => {
                g.tick(12); g.set_hl(0x000B);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x603B);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); g.pc = g.hl(); return;
            }
            0x603F => {
                g.tick(12); g.set_hl(0x0005);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x58);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x604C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6048;
                if g.should_yield() { return; }
                continue;
            }
            0x6048 => {
                g.tick(8); g.alu_sub(0x02);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x604C => {
                g.tick(12); g.set_hl(0x000B);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.pc = 0x6051;
                if g.should_yield() { return; }
            }
            0x6051 => {
                g.tick(12); g.set_hl(0x000C);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.d = 0x08;
                g.tick(16); g.push16(0x605C); g.pc = 0x6079; return;
            }
            0x605C => {
                g.tick(12); g.set_hl(0x0007);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6062 => {
                g.tick(12); g.set_hl(0x000B);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.set_hl(0x0004);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x606E => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6079 => {
                g.tick(8); g.alu_and(0x3F);
                g.tick(8); g.alu_cp(0x20);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6084;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x607F;
                if g.should_yield() { return; }
                continue;
            }
            0x607F => {
                g.tick(16); g.push16(0x6082); g.pc = 0x608E; return;
            }
            0x6082 => {
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6084 => {
                g.tick(8); g.alu_and(0x1F);
                g.tick(16); g.push16(0x6089); g.pc = 0x608E; return;
            }
            0x6089 => {
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.alu_xor(0xFF);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x608E => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x60AA);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(12); g.set_hl(0x0000);
                g.pc = 0x609D;
                if g.should_yield() { return; }
            }
            0x609D => {
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x60A2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60A1;
                if g.should_yield() { return; }
                continue;
            }
            0x60A1 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.pc = 0x60A2;
                if g.should_yield() { return; }
            }
            0x60A2 => {
                g.tick(8);
                let v_r = g.cb_sla(g.e); g.e = v_r;
                g.tick(8);
                let v_r = g.cb_rl(g.d); g.d = v_r;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x609D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60A9;
                if g.should_yield() { return; }
                continue;
            }
            0x60A9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x60AA => {
                g.tick(4);
                g.tick(4);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4);
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.l; g.alu_or(v_t);
                g.tick(4);
                g.tick(8); g.alu_add(0x00);
                g.tick(8); g.push16(g.de());
                g.tick(4);
                g.tick(4); g.write8(0xFF00 | (g.c as u16), g.a);
                g.tick(4);
                g.pc = 0x60C2;
                return;
            }
            0x6100 => {
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6102;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6103;
                if g.should_yield() { return; }
                continue;
            }
            0x6102 => {
                g.tick(8); g.push16(0x6103); g.pc = 0x0038; return;
            }
            0x6103 => {
                g.tick(12); g.set_bc(0x0204);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.alu_cp(0x04);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.b = 0x04;
                g.tick(8); g.alu_cp(0x07);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12); g.write8(0x0904, (g.sp & 0xFF) as u8); g.write8(0x0905, (g.sp >> 8) as u8);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.alu_cp(0x0A);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x611A;
                    return;
                }
                g.tick(8);
                g.pc = 0x611B;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

