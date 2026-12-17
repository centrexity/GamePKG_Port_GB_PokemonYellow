// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x10 (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_10_576f(g: &mut Gb) {
    loop {
        match g.pc {
            0x576F => {
                g.tick(16); g.push16(0x5772); g.pc = 0x549B; return;
            }
            0x5772 => {
                g.tick(12); g.set_hl(0xC3F0);
                g.tick(8); g.a = 0x5E;
                g.tick(8); g.c = 0x0E;
                g.pc = 0x5779;
                if g.should_yield() { return; }
            }
            0x5779 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5779;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x577D;
                if g.should_yield() { return; }
                continue;
            }
            0x577D => {
                g.tick(8); g.a = 0x5F;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_de(0x0014);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.a = 0x61;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.a = 0x60;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.a = 0x5D;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC447);
                g.tick(8); g.b = 0x06;
                g.tick(16); g.push16(0x579C); g.pc = 0x59FB; return;
            }
            0x579C => {
                g.tick(12); g.set_hl(0xC3A6);
                g.tick(12); g.set_bc(0x0207);
                g.tick(16); g.push16(0x57A5); g.pc = 0x16F0; return;
            }
            0x57A5 => {
                g.tick(12); g.set_hl(0xC3CF);
                g.tick(12); g.set_de(0xD886);
                g.tick(16); g.push16(0x57AE); g.pc = 0x1723; return;
            }
            0x57AE => {
                g.tick(16);
                g.pc = 0x1E64;
                return;
            }
            0x57B1 => {
                g.tick(16); g.push16(0x57B4); g.pc = 0x549B; return;
            }
            0x57B4 => {
                g.tick(12); g.set_hl(0xC3F0);
                g.tick(8); g.a = 0x5E;
                g.tick(8); g.c = 0x14;
                g.pc = 0x57BB;
                if g.should_yield() { return; }
            }
            0x57BB => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57BB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57BF;
                if g.should_yield() { return; }
                continue;
            }
            0x57BF => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x57C0 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xC3F0);
                g.tick(16); g.push16(0x57C7); g.pc = 0x0BAA; return;
            }
            0x57C7 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.write8(0xFFD2, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.write8(0xFFD1, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFFD0, g.a);
                g.tick(8); g.c = 0x0A;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x57D7 => {
                g.tick(12); g.a = g.read8(0xD089);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x08;
                g.pc = 0x57DD;
                if g.should_yield() { return; }
            }
            0x57DD => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57E7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57E1;
                if g.should_yield() { return; }
                continue;
            }
            0x57E1 => {
                g.tick(8); g.a = g.read8(0xFFAE);
                g.tick(8); g.alu_sub(0x02);
                g.tick(12);
                g.pc = 0x57EB;
                if g.should_yield() { return; }
                continue;
            }
            0x57E7 => {
                g.tick(8); g.a = g.read8(0xFFAE);
                g.tick(8); g.alu_add(0x02);
                g.pc = 0x57EB;
                if g.should_yield() { return; }
            }
            0x57EB => {
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(16); g.push16(0x57F0); g.pc = 0x1E64; return;
            }
            0x57F0 => {
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57DD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57F3;
                if g.should_yield() { return; }
                continue;
            }
            0x57F3 => {
                g.tick(16); g.push16(0x57F6); g.pc = 0x57FA; return;
            }
            0x57F6 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57D7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57F9;
                if g.should_yield() { return; }
                continue;
            }
            0x57F9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x57FA => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = g.read8(0xFF47);
                g.tick(8); g.alu_xor(0x3C);
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x5806); g.pc = 0x3021; return;
            }
            0x5806 => {
                g.tick(12); g.set_hl(0xC302);
                g.tick(12); g.set_de(0x0004);
                g.tick(8); g.c = 0x14;
                g.pc = 0x580E;
                if g.should_yield() { return; }
            }
            0x580E => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_xor(0x40);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x580E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5816;
                if g.should_yield() { return; }
                continue;
            }
            0x5816 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x581A => {
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x592F);
                g.tick(16); g.push16(0x5822); g.pc = 0x3E84; return;
            }
            0x5822 => {
                g.tick(16); g.push16(0x5825); g.pc = 0x586D; return;
            }
            0x5825 => {
                g.tick(12); g.set_hl(0xC300);
                g.tick(8); g.c = 0x14;
                g.pc = 0x582A;
                if g.should_yield() { return; }
            }
            0x582A => {
                g.tick(12); g.a = g.read8(0xD081);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD080);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x582A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5839;
                if g.should_yield() { return; }
                continue;
            }
            0x5839 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x583A => {
                g.tick(12); g.a = g.read8(0xD089);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x584B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5840;
                if g.should_yield() { return; }
                continue;
            }
            0x5840 => {
                g.tick(12); g.set_bc(0x0400);
                g.tick(16); g.push16(0x5846); g.pc = 0x5854; return;
            }
            0x5846 => {
                g.tick(12); g.set_bc(0x000A);
                g.tick(12);
                g.pc = 0x5854;
                return;
            }
            0x584B => {
                g.tick(12); g.set_bc(0x00F6);
                g.tick(16); g.push16(0x5851); g.pc = 0x5854; return;
            }
            0x5851 => {
                g.tick(12); g.set_bc(0xFC00);
                g.pc = 0x5854;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_10_5854(g: &mut Gb) {
    loop {
        match g.pc {
            0x5854 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xD080, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xD081, g.a);
                g.tick(8); g.d = 0x04;
                g.pc = 0x585E;
                if g.should_yield() { return; }
            }
            0x585E => {
                g.tick(16); g.push16(0x5861); g.pc = 0x5825; return;
            }
            0x5861 => {
                g.tick(16); g.push16(0x5864); g.pc = 0x57FA; return;
            }
            0x5864 => {
                g.tick(8); g.c = 0x08;
                g.tick(16); g.push16(0x5869); g.pc = 0x372F; return;
            }
            0x5869 => {
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x585E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x586C;
                if g.should_yield() { return; }
                continue;
            }
            0x586C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x586D => {
                g.tick(12); g.set_hl(0x5889);
                g.tick(8); g.c = 0x04;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x5873;
                if g.should_yield() { return; }
            }
            0x5873 => {
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x5882); g.pc = 0x3A84; return;
            }
            0x5882 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5873;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5888;
                if g.should_yield() { return; }
                continue;
            }
            0x5888 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58B9 => {
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(12); g.write8(0xCF1C, g.a);
                g.tick(8); g.b = 0x0B;
                g.tick(8); g.c = 0x00;
                g.tick(16); g.push16(0x58C9); g.pc = 0x3E05; return;
            }
            0x58C9 => {
                g.tick(8); g.a = g.read8(0xFFBA);
                g.tick(8); g.alu_xor(0x01);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x58D2); g.pc = 0x132F; return;
            }
            0x58D2 => {
                g.tick(12); g.set_hl(0xC3CF);
                g.tick(16); g.push16(0x58D8); g.pc = 0x1144; return;
            }
            0x58D8 => {
                g.tick(8); g.c = 0x0A;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x58DD => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x58E4); g.pc = 0x16DD; return;
            }
            0x58E4 => {
                g.tick(8); g.a = 0xE3;
                g.tick(8); g.write8(0xFF40, g.a);
                g.tick(8); g.a = 0x07;
                g.tick(8); g.write8(0xFF4B, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(8); g.a = 0x90;
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58F4 => {
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x58F9); g.pc = 0x372F; return;
            }
            0x58F9 => {
                g.tick(16); g.push16(0x58FC); g.pc = 0x1E64; return;
            }
            0x58FC => {
                g.tick(8); g.a = g.read8(0xFF4B);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF4B, g.a);
                g.tick(8); g.alu_cp(0xA1);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58F9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5906;
                if g.should_yield() { return; }
                continue;
            }
            0x5906 => {
                g.tick(16); g.push16(0x5909); g.pc = 0x549B; return;
            }
            0x5909 => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x590E); g.pc = 0x372F; return;
            }
            0x590E => {
                g.tick(8); g.a = 0x07;
                g.tick(8); g.write8(0xFF4B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5913 => {
                g.tick(12); g.set_hl(0x5921);
                g.tick(16); g.push16(0x5919); g.pc = 0x3C36; return;
            }
            0x5919 => {
                g.tick(8); g.c = 0xC8;
                g.tick(16); g.push16(0x591E); g.pc = 0x372F; return;
            }
            0x591E => {
                g.tick(16);
                g.pc = 0x58F4;
                if g.should_yield() { return; }
                continue;
            }
            0x5926 => {
                g.tick(12); g.set_hl(0x5938);
                g.tick(16); g.push16(0x592C); g.pc = 0x3C36; return;
            }
            0x592C => {
                g.tick(16); g.push16(0x592F); g.pc = 0x5496; return;
            }
            0x592F => {
                g.tick(12); g.set_hl(0x593D);
                g.tick(16); g.push16(0x5935); g.pc = 0x3C36; return;
            }
            0x5935 => {
                g.tick(16);
                g.pc = 0x5496;
                return;
            }
            0x5942 => {
                g.tick(12); g.set_hl(0x5957);
                g.tick(16); g.push16(0x5948); g.pc = 0x3C36; return;
            }
            0x5948 => {
                g.tick(16); g.push16(0x594B); g.pc = 0x5496; return;
            }
            0x594B => {
                g.tick(12); g.set_hl(0x595C);
                g.tick(16); g.push16(0x5951); g.pc = 0x3C36; return;
            }
            0x5951 => {
                g.tick(16); g.push16(0x5954); g.pc = 0x5496; return;
            }
            0x5954 => {
                g.tick(16);
                g.pc = 0x58F4;
                if g.should_yield() { return; }
                continue;
            }
            0x5961 => {
                g.tick(12); g.set_hl(0x596A);
                g.tick(16); g.push16(0x5967); g.pc = 0x3C36; return;
            }
            0x5967 => {
                g.tick(16);
                g.pc = 0x5496;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_10_596f(g: &mut Gb) {
    loop {
        match g.pc {
            0x596F => {
                g.tick(12); g.set_hl(0x5981);
                g.tick(16); g.push16(0x5975); g.pc = 0x3C36; return;
            }
            0x5975 => {
                g.tick(16); g.push16(0x5978); g.pc = 0x5496; return;
            }
            0x5978 => {
                g.tick(12); g.set_hl(0x5986);
                g.tick(16); g.push16(0x597E); g.pc = 0x3C36; return;
            }
            0x597E => {
                g.tick(16);
                g.pc = 0x5496;
                return;
            }
            0x598B => {
                g.tick(12); g.write8(0xD07B, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x5997 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x59A0); g.pc = 0x5A02; return;
            }
            0x59A0 => {
                g.tick(12); g.set_hl(0x582D);
                g.tick(8); g.b = 0x3E;
                g.tick(16); g.push16(0x59A8); g.pc = 0x3E84; return;
            }
            0x59A8 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x59B0); g.pc = 0x0082; return;
            }
            0x59B0 => {
                g.tick(16); g.push16(0x59B3); g.pc = 0x1E64; return;
            }
            0x59B3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59DD => {
                g.tick(12); g.set_hl(0x9C00);
                g.tick(12); g.set_bc(0x0240);
                g.tick(12);
                g.pc = 0x59EB;
                if g.should_yield() { return; }
                continue;
            }
            0x59E5 => {
                g.tick(12); g.set_hl(0xC3F0);
                g.tick(12); g.set_bc(0x00C8);
                g.pc = 0x59EB;
                if g.should_yield() { return; }
            }
            0x59EB => {
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59EB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59F3;
                if g.should_yield() { return; }
                continue;
            }
            0x59F3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59F4 => {
                g.tick(8); g.a = 0x01;
                g.pc = 0x59F6;
                if g.should_yield() { return; }
            }
            0x59F6 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59F6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59FA;
                if g.should_yield() { return; }
                continue;
            }
            0x59FA => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59FB => {
                g.tick(8); g.c = 0x00;
                g.tick(8); g.a = 0x31;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x5A02 => {
                g.tick(8); g.b = 0x0C;
                g.tick(16); g.push16(0x5A07); g.pc = 0x3E05; return;
            }
            0x5A07 => {
                g.tick(8); g.b = 0x01;
                g.tick(12); g.set_hl(0x4337);
                g.tick(16); g.push16(0x5A0F); g.pc = 0x3E84; return;
            }
            0x5A0F => {
                g.tick(8); g.a = 0xE4;
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x5A16); g.pc = 0x3021; return;
            }
            0x5A16 => {
                g.tick(8); g.c = 0xB4;
                g.tick(16); g.push16(0x5A1B); g.pc = 0x372F; return;
            }
            0x5A1B => {
                g.tick(16); g.push16(0x5A1E); g.pc = 0x16DD; return;
            }
            0x5A1E => {
                g.tick(16); g.push16(0x5A21); g.pc = 0x0061; return;
            }
            0x5A21 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD058, g.a);
                g.tick(16); g.push16(0x5A28); g.pc = 0x5A82; return;
            }
            0x5A28 => {
                g.tick(12); g.set_hl(0x9000);
                g.tick(12); g.set_bc(0x0010);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x5A32); g.pc = 0x166E; return;
            }
            0x5A32 => {
                g.tick(12); g.set_hl(0x9010);
                g.tick(12); g.set_bc(0x0010);
                g.tick(8); g.a = 0xFF;
                g.tick(16); g.push16(0x5A3D); g.pc = 0x166E; return;
            }
            0x5A3D => {
                g.tick(12); g.set_hl(0x5AA6);
                g.tick(12); g.set_de(0x9600);
                g.tick(12); g.set_bc(0x0140);
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x5A4B); g.pc = 0x009D; return;
            }
            0x5A4B => {
                g.tick(12); g.set_hl(0x5AA6);
                g.tick(12); g.set_de(0x8800);
                g.tick(12); g.set_bc(0x0140);
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x5A59); g.pc = 0x009D; return;
            }
            0x5A59 => {
                g.tick(16); g.push16(0x5A5C); g.pc = 0x007B; return;
            }
            0x5A5C => {
                g.tick(12); g.set_hl(0xFF40);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(8); g.c = 0x40;
                g.tick(16); g.push16(0x5A68); g.pc = 0x372F; return;
            }
            0x5A68 => {
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x404A);
                g.tick(16); g.push16(0x5A70); g.pc = 0x3E84; return;
            }
            0x5A70 => {
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5A79;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5A74;
                if g.should_yield() { return; }
                continue;
            }
            0x5A74 => {
                g.tick(8); g.c = 0x28;
                g.tick(16); g.push16(0x5A79); g.pc = 0x372F; return;
            }
            0x5A79 => {
                g.tick(16); g.push16(0x5A7C); g.pc = 0x59E5; return;
            }
            0x5A7C => {
                g.tick(16); g.push16(0x5A7F); g.pc = 0x0082; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_10_5a7f(g: &mut Gb) {
    loop {
        match g.pc {
            0x5A7F => {
                g.tick(16);
                g.pc = 0x3DDB;
                return;
            }
            0x5A82 => {
                g.tick(16); g.push16(0x5A85); g.pc = 0x59DD; return;
            }
            0x5A85 => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(8); g.c = 0x50;
                g.tick(16); g.push16(0x5A8D); g.pc = 0x59F4; return;
            }
            0x5A8D => {
                g.tick(12); g.set_hl(0xC4B8);
                g.tick(8); g.c = 0x50;
                g.tick(16); g.push16(0x5A95); g.pc = 0x59F4; return;
            }
            0x5A95 => {
                g.tick(12); g.set_hl(0x9C00);
                g.tick(8); g.c = 0x80;
                g.tick(16); g.push16(0x5A9D); g.pc = 0x59F4; return;
            }
            0x5A9D => {
                g.tick(12); g.set_hl(0x9DC0);
                g.tick(8); g.c = 0x80;
                g.tick(16);
                g.pc = 0x59F4;
                return;
            }
            0x5BE6 => {
                g.tick(12); g.set_hl(0xC3A5);
                g.tick(12); g.set_de(0x5C62);
                g.tick(16); g.push16(0x5BEF); g.pc = 0x1723; return;
            }
            0x5BEF => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.a = 0x3A;
                g.tick(16); g.push16(0x5BFA); g.pc = 0x3EB4; return;
            }
            0x5BFA => {
                g.tick(12); g.set_hl(0xC3A9);
                g.tick(12); g.set_de(0xD11D);
                g.tick(12); g.set_bc(0x8103);
                g.tick(16); g.push16(0x5C06); g.pc = 0x3C5B; return;
            }
            0x5C06 => {
                g.tick(12); g.set_hl(0xC3CD);
                g.tick(12); g.set_de(0xCF4A);
                g.tick(16); g.push16(0x5C0F); g.pc = 0x1723; return;
            }
            0x5C0F => {
                g.tick(12); g.set_hl(0xC3F8);
                g.tick(12); g.set_de(0xCD41);
                g.tick(16); g.push16(0x5C18); g.pc = 0x1723; return;
            }
            0x5C18 => {
                g.tick(12); g.set_hl(0xC420);
                g.tick(12); g.set_de(0xCD4C);
                g.tick(12); g.set_bc(0x8205);
                g.tick(16);
                g.pc = 0x3C5B;
                return;
            }
            0x5C24 => {
                g.tick(12); g.set_hl(0xC46D);
                g.tick(12); g.set_de(0x5C62);
                g.tick(16); g.push16(0x5C2D); g.pc = 0x1723; return;
            }
            0x5C2D => {
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.a = 0x3A;
                g.tick(16); g.push16(0x5C38); g.pc = 0x3EB4; return;
            }
            0x5C38 => {
                g.tick(12); g.set_hl(0xC471);
                g.tick(12); g.set_de(0xD11D);
                g.tick(12); g.set_bc(0x8103);
                g.tick(16); g.push16(0x5C44); g.pc = 0x3C5B; return;
            }
            0x5C44 => {
                g.tick(12); g.set_hl(0xC495);
                g.tick(12); g.set_de(0xCD6D);
                g.tick(16); g.push16(0x5C4D); g.pc = 0x1723; return;
            }
            0x5C4D => {
                g.tick(12); g.set_hl(0xC4C0);
                g.tick(12); g.set_de(0xCD4E);
                g.tick(16); g.push16(0x5C56); g.pc = 0x1723; return;
            }
            0x5C56 => {
                g.tick(12); g.set_hl(0xC4E8);
                g.tick(12); g.set_de(0xCD59);
                g.tick(12); g.set_bc(0x8205);
                g.tick(16);
                g.pc = 0x3C5B;
                return;
            }
            0x5C70 => {
                g.tick(16); g.push16(0x5C73); g.pc = 0x5F06; return;
            }
            0x5C73 => {
                g.tick(16); g.push16(0x5C76); g.pc = 0x381E; return;
            }
            0x5C76 => {
                g.tick(8); g.a = g.read8(0xFFB5);
                g.tick(8); g.alu_and(0x0A);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C94;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C7C;
                if g.should_yield() { return; }
                continue;
            }
            0x5C7C => {
                g.tick(16); g.push16(0x5C7F); g.pc = 0x5EB7; return;
            }
            0x5C7F => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5C86;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C81;
                if g.should_yield() { return; }
                continue;
            }
            0x5C81 => {
                g.tick(16); g.push16(0x5C84); g.pc = 0x5C95; return;
            }
            0x5C84 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5C94;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C86;
                if g.should_yield() { return; }
                continue;
            }
            0x5C86 => {
                g.tick(16); g.push16(0x5C89); g.pc = 0x5EE9; return;
            }
            0x5C89 => {
                g.tick(16); g.push16(0x5C8C); g.pc = 0x1E64; return;
            }
            0x5C8C => {
                g.tick(16); g.push16(0x5C8F); g.pc = 0x1E64; return;
            }
            0x5C8F => {
                g.tick(16); g.push16(0x5C92); g.pc = 0x1E64; return;
            }
            0x5C92 => {
                g.tick(12);
                g.pc = 0x5C73;
                if g.should_yield() { return; }
                continue;
            }
            0x5C94 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5C95 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x5CA4);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); g.pc = g.hl(); return;
            }
            0x5CB4 => {
                g.tick(16); g.push16(0x5CB7); g.pc = 0x5D07; return;
            }
            0x5CB7 => {
                g.tick(8); g.a = g.read8(0xFFB5);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5CC3;
                    return;
                }
                g.tick(8);
                g.pc = 0x5CBD;
                if g.should_yield() { return; }
                continue;
            }
            0x5CBD => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5CCE;
                    return;
                }
                g.tick(8);
                g.pc = 0x5CC1;
                if g.should_yield() { return; }
                continue;
            }
            0x5CC1 => {
                g.tick(12);
                g.pc = 0x5CE0;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_10_5cc3(g: &mut Gb) {
    loop {
        match g.pc {
            0x5CC3 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x02);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5CCA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5CC8;
                if g.should_yield() { return; }
                continue;
            }
            0x5CC8 => {
                g.tick(8); g.c = 0xFF;
                g.pc = 0x5CCA;
                if g.should_yield() { return; }
            }
            0x5CCA => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12);
                g.pc = 0x5CD6;
                if g.should_yield() { return; }
                continue;
            }
            0x5CCE => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5CD4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5CD2;
                if g.should_yield() { return; }
                continue;
            }
            0x5CD2 => {
                g.tick(8); g.c = 0x03;
                g.pc = 0x5CD4;
                if g.should_yield() { return; }
            }
            0x5CD4 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.pc = 0x5CD6;
                if g.should_yield() { return; }
            }
            0x5CD6 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD354);
                g.tick(8); g.alu_and(0xF0);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(12); g.write8(0xD354, g.a);
                g.pc = 0x5CE0;
                if g.should_yield() { return; }
            }
            0x5CE0 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x5CF2);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(12); g.set_hl(0xC3D6);
                g.tick(16); g.push16(0x5CF0); g.pc = 0x1723; return;
            }
            0x5CF0 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D07 => {
                g.tick(12); g.a = g.read8(0xD354);
                g.tick(8); g.alu_and(0x0F);
                g.tick(8); g.alu_cp(0x05);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D1A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D10;
                if g.should_yield() { return; }
                continue;
            }
            0x5D10 => {
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D20;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D14;
                if g.should_yield() { return; }
                continue;
            }
            0x5D14 => {
                g.tick(8); g.c = 0x01;
                g.tick(12); g.set_de(0x0105);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D1A => {
                g.tick(8); g.c = 0x02;
                g.tick(12); g.set_de(0x0301);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D20 => {
                g.tick(8); g.c = 0x00;
                g.tick(12); g.set_de(0x0503);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D26 => {
                g.tick(8); g.a = g.read8(0xFFB5);
                g.tick(8); g.alu_and(0x30);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D33;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D2C;
                if g.should_yield() { return; }
                continue;
            }
            0x5D2C => {
                g.tick(12); g.a = g.read8(0xD354);
                g.tick(8); g.alu_and(0x80);
                g.tick(12);
                g.pc = 0x5D3B;
                if g.should_yield() { return; }
                continue;
            }
            0x5D33 => {
                g.tick(12); g.a = g.read8(0xD354);
                g.tick(8); g.alu_xor(0x80);
                g.tick(12); g.write8(0xD354, g.a);
                g.pc = 0x5D3B;
                if g.should_yield() { return; }
            }
            0x5D3B => {
                g.tick(12); g.set_bc(0x0000);
                g.tick(8);
                let v_r = g.cb_sla(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_rl(g.c); g.c = v_r;
                g.tick(12); g.set_hl(0x5D52);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(12); g.set_hl(0xC3FE);
                g.tick(16); g.push16(0x5D50); g.pc = 0x1723; return;
            }
            0x5D50 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D5E => {
                g.tick(8); g.a = g.read8(0xFFB5);
                g.tick(8); g.alu_and(0x30);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D6B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D64;
                if g.should_yield() { return; }
                continue;
            }
            0x5D64 => {
                g.tick(12); g.a = g.read8(0xD354);
                g.tick(8); g.alu_and(0x40);
                g.tick(12);
                g.pc = 0x5D73;
                if g.should_yield() { return; }
                continue;
            }
            0x5D6B => {
                g.tick(12); g.a = g.read8(0xD354);
                g.tick(8); g.alu_xor(0x40);
                g.tick(12); g.write8(0xD354, g.a);
                g.pc = 0x5D73;
                if g.should_yield() { return; }
            }
            0x5D73 => {
                g.tick(12); g.set_bc(0x0000);
                g.tick(8);
                let v_r = g.cb_sla(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_sla(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_rl(g.c); g.c = v_r;
                g.tick(12); g.set_hl(0x5D8C);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(12); g.set_hl(0xC426);
                g.tick(16); g.push16(0x5D8A); g.pc = 0x1723; return;
            }
            0x5D8A => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D9C => {
                g.tick(12); g.a = g.read8(0xD354);
                g.tick(8); g.alu_and(0x30);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.a = g.read8(0xFFB5);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5DB0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5DAA;
                if g.should_yield() { return; }
                continue;
            }
            0x5DAA => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5DB6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5DAE;
                if g.should_yield() { return; }
                continue;
            }
            0x5DAE => {
                g.tick(12);
                g.pc = 0x5DCA;
                if g.should_yield() { return; }
                continue;
            }
            0x5DB0 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x03);
                g.tick(12);
                g.pc = 0x5DBA;
                if g.should_yield() { return; }
                continue;
            }
            0x5DB6 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x03);
                g.pc = 0x5DBA;
                if g.should_yield() { return; }
            }
            0x5DBA => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF25, g.a);
                g.tick(12); g.a = g.read8(0xD354);
                g.tick(8); g.alu_and(0xCF);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(12); g.write8(0xD354, g.a);
                g.pc = 0x5DCA;
                if g.should_yield() { return; }
            }
            0x5DCA => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x5DDC);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(12); g.set_hl(0xC448);
                g.tick(16); g.push16(0x5DDA); g.pc = 0x1723; return;
            }
            0x5DDA => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E0C => {
                g.tick(16); g.push16(0x5E0F); g.pc = 0x5E7B; return;
            }
            0x5E0F => {
                g.tick(8); g.a = g.read8(0xFFB5);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E1B;
                    return;
                }
                g.tick(8);
                g.pc = 0x5E15;
                if g.should_yield() { return; }
                continue;
            }
            0x5E15 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E26;
                    return;
                }
                g.tick(8);
                g.pc = 0x5E19;
                if g.should_yield() { return; }
                continue;
            }
            0x5E19 => {
                g.tick(12);
                g.pc = 0x5E32;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_10_5e1b(g: &mut Gb) {
    loop {
        match g.pc {
            0x5E1B => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5E22;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E20;
                if g.should_yield() { return; }
                continue;
            }
            0x5E20 => {
                g.tick(8); g.c = 0xFF;
                g.pc = 0x5E22;
                if g.should_yield() { return; }
            }
            0x5E22 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12);
                g.pc = 0x5E2E;
                if g.should_yield() { return; }
                continue;
            }
            0x5E26 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E2C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E2A;
                if g.should_yield() { return; }
                continue;
            }
            0x5E2A => {
                g.tick(8); g.c = 0x05;
                g.pc = 0x5E2C;
                if g.should_yield() { return; }
            }
            0x5E2C => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.pc = 0x5E2E;
                if g.should_yield() { return; }
            }
            0x5E2E => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.write8(0xD497, g.a);
                g.pc = 0x5E32;
                if g.should_yield() { return; }
            }
            0x5E32 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x5E44);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(12); g.set_hl(0xC470);
                g.tick(16); g.push16(0x5E42); g.pc = 0x1723; return;
            }
            0x5E42 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E7B => {
                g.tick(12); g.a = g.read8(0xD497);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E93;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E81;
                if g.should_yield() { return; }
                continue;
            }
            0x5E81 => {
                g.tick(8); g.alu_cp(0x20);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E99;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E85;
                if g.should_yield() { return; }
                continue;
            }
            0x5E85 => {
                g.tick(8); g.alu_cp(0x60);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E9F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E89;
                if g.should_yield() { return; }
                continue;
            }
            0x5E89 => {
                g.tick(8); g.alu_cp(0x7F);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EA5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E8D;
                if g.should_yield() { return; }
                continue;
            }
            0x5E8D => {
                g.tick(8); g.c = 0x02;
                g.tick(12); g.set_de(0x2060);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E93 => {
                g.tick(8); g.c = 0x00;
                g.tick(12); g.set_de(0x7F20);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E99 => {
                g.tick(8); g.c = 0x01;
                g.tick(12); g.set_de(0x0040);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E9F => {
                g.tick(8); g.c = 0x03;
                g.tick(12); g.set_de(0x407F);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EA5 => {
                g.tick(8); g.c = 0x04;
                g.tick(12); g.set_de(0x6000);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EAB => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EAD => {
                g.tick(8); g.a = g.read8(0xFFB5);
                g.tick(8); g.alu_and(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EB5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EB3;
                if g.should_yield() { return; }
                continue;
            }
            0x5EB3 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EB5 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EB7 => {
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(8); g.a = g.read8(0xFFB5);
                g.tick(8); g.alu_cp(0x80);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EC6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EC0;
                if g.should_yield() { return; }
                continue;
            }
            0x5EC0 => {
                g.tick(8); g.alu_cp(0x40);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5ED8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EC4;
                if g.should_yield() { return; }
                continue;
            }
            0x5EC4 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EC6 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x07);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5ECF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5ECB;
                if g.should_yield() { return; }
                continue;
            }
            0x5ECB => {
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5ECF => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5ED5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5ED3;
                if g.should_yield() { return; }
                continue;
            }
            0x5ED3 => {
                g.tick(8); g.write8(g.hl(), 0x06);
                g.pc = 0x5ED5;
                if g.should_yield() { return; }
            }
            0x5ED5 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5ED8 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x07);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EE1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EDD;
                if g.should_yield() { return; }
                continue;
            }
            0x5EDD => {
                g.tick(8); g.write8(g.hl(), 0x04);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EE1 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EE6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EE4;
                if g.should_yield() { return; }
                continue;
            }
            0x5EE4 => {
                g.tick(8); g.write8(g.hl(), 0x08);
                g.pc = 0x5EE6;
                if g.should_yield() { return; }
            }
            0x5EE6 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EE9 => {
                g.tick(12); g.set_hl(0xC3B5);
                g.tick(12); g.set_de(0x0014);
                g.tick(8); g.c = 0x10;
                g.pc = 0x5EF1;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_10_5ef1(g: &mut Gb) {
    loop {
        match g.pc {
            0x5EF1 => {
                g.tick(8); g.write8(g.hl(), 0x7F);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EF1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EF7;
                if g.should_yield() { return; }
                continue;
            }
            0x5EF7 => {
                g.tick(12); g.set_hl(0xC3C9);
                g.tick(12); g.set_bc(0x0028);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(16); g.push16(0x5F03); g.pc = 0x3A74; return;
            }
            0x5F03 => {
                g.tick(8); g.write8(g.hl(), 0xED);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F06 => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x1012);
                g.tick(16); g.push16(0x5F0F); g.pc = 0x16F0; return;
            }
            0x5F0F => {
                g.tick(12); g.set_hl(0xC3CA);
                g.tick(12); g.set_de(0x5F3E);
                g.tick(16); g.push16(0x5F18); g.pc = 0x1723; return;
            }
            0x5F18 => {
                g.tick(12); g.set_hl(0xC4E2);
                g.tick(12); g.set_de(0x5F73);
                g.tick(16); g.push16(0x5F21); g.pc = 0x1723; return;
            }
            0x5F21 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(8); g.c = 0x05;
                g.pc = 0x5F27;
                if g.should_yield() { return; }
            }
            0x5F27 => {
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x5F2B); g.pc = 0x5C95; return;
            }
            0x5F2B => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5F27;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F33;
                if g.should_yield() { return; }
                continue;
            }
            0x5F33 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x5F3D); g.pc = 0x3DDB; return;
            }
            0x5F3D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7760 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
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

