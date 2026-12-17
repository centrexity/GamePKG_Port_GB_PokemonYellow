// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x0F (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_0f_46c5(g: &mut Gb) {
    loop {
        match g.pc {
            0x46C5 => {
                g.tick(12); g.a = g.read8(0xD030);
                g.tick(8); g.alu_cp(0x2B);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x46D3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x46CC;
                if g.should_yield() { return; }
                continue;
            }
            0x46CC => {
                g.tick(8); g.b = 0xFC;
                g.tick(12); g.set_hl(0xD732);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.pc = 0x46D3;
                if g.should_yield() { return; }
            }
            0x46D3 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                g.tick(4); let v_t = g.b; g.a = v_t;
                if !g.flag_z() {
                    g.tick(16); g.push16(0x46DC); g.pc = 0x4710; return;
                }
                g.tick(12);
                g.pc = 0x46DC;
                if g.should_yield() { return; }
                continue;
            }
            0x46DC => {
                g.tick(12); g.set_hl(0x470B);
                g.tick(16); g.push16(0x46E2); g.pc = 0x3C36; return;
            }
            0x46E2 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x46E8;
                if g.should_yield() { return; }
                continue;
            }
            0x46E8 => {
                g.tick(16); g.push16(0x46EB); g.pc = 0x6E9E; return;
            }
            0x46EB => {
                g.tick(8); g.c = 0x28;
                g.tick(16); g.push16(0x46F0); g.pc = 0x372F; return;
            }
            0x46F0 => {
                g.tick(16); g.push16(0x46F3); g.pc = 0x331D; return;
            }
            0x46F3 => {
                g.tick(12); g.set_hl(0x4706);
                g.tick(16); g.push16(0x46F9); g.pc = 0x3C36; return;
            }
            0x46F9 => {
                g.tick(12); g.set_de(0xD348);
                g.tick(12); g.set_hl(0xD07A);
                g.tick(8); g.c = 0x03;
                g.tick(8); g.a = 0x0B;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x4710 => {
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x4714); g.pc = 0x2233; return;
            }
            0x4714 => {
                g.tick(8); g.c = 0x08;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x471A); g.pc = 0x2211; return;
            }
            0x471A => {
                g.tick(16);
                g.pc = 0x3DDB;
                return;
            }
            0x471D => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCCF0, g.a);
                g.tick(16); g.push16(0x4725); g.pc = 0x475E; return;
            }
            0x4725 => {
                g.tick(16); g.push16(0x4728); g.pc = 0x4AE8; return;
            }
            0x4728 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x489C;
                    return;
                }
                g.tick(12);
                g.pc = 0x472D;
                if g.should_yield() { return; }
                continue;
            }
            0x472D => {
                g.tick(12); g.set_hl(0xCFE5);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4742;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4734;
                if g.should_yield() { return; }
                continue;
            }
            0x4734 => {
                g.tick(16); g.push16(0x4737); g.pc = 0x457D; return;
            }
            0x4737 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x473C;
                if g.should_yield() { return; }
                continue;
            }
            0x473C => {
                g.tick(16); g.push16(0x473F); g.pc = 0x4665; return;
            }
            0x473F => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x46B8;
                    return;
                }
                g.tick(12);
                g.pc = 0x4742;
                if g.should_yield() { return; }
                continue;
            }
            0x4742 => {
                g.tick(16); g.push16(0x4745); g.pc = 0x47FF; return;
            }
            0x4745 => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4746;
                if g.should_yield() { return; }
                continue;
            }
            0x4746 => {
                g.tick(16); g.push16(0x4749); g.pc = 0x483C; return;
            }
            0x4749 => {
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4249;
                    return;
                }
                g.tick(12);
                g.pc = 0x474C;
                if g.should_yield() { return; }
                continue;
            }
            0x474C => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(16); g.push16(0x4754); g.pc = 0x467A; return;
            }
            0x4754 => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4218;
                    return;
                }
                g.tick(12);
                g.pc = 0x4757;
                if g.should_yield() { return; }
                continue;
            }
            0x4757 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(16);
                g.pc = 0x4249;
                return;
            }
            0x475E => {
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0xD057);
                g.tick(8); g.b = 0x00;
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x476C); g.pc = 0x3EB4; return;
            }
            0x476C => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFB; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD082);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4781;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4778;
                if g.should_yield() { return; }
                continue;
            }
            0x4778 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xD082, g.a);
                g.tick(16); g.push16(0x4780); g.pc = 0x373E; return;
            }
            0x4780 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x4781;
                if g.should_yield() { return; }
            }
            0x4781 => {
                g.tick(12); g.set_hl(0xCD05);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xD017, g.a);
                g.tick(16); g.push16(0x478C); g.pc = 0x4E08; return;
            }
            0x478C => {
                g.tick(12); g.set_hl(0xC435);
                g.tick(12); g.set_bc(0x050B);
                g.tick(16); g.push16(0x4795); g.pc = 0x1692; return;
            }
            0x4795 => {
                g.tick(12); g.set_hl(0xC469);
                g.tick(12); g.set_de(0xC47D);
                g.tick(16); g.push16(0x479E); g.pc = 0x48F8; return;
            }
            0x479E => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF0B, g.a);
                g.tick(12); g.a = g.read8(0xCCF0);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x47A8;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_47a8(g: &mut Gb) {
    loop {
        match g.pc {
            0x47A8 => {
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0x4E18);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x47B6); g.pc = 0x3E84; return;
            }
            0x47B6 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x47C4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x47B8;
                if g.should_yield() { return; }
                continue;
            }
            0x47B8 => {
                g.tick(8); g.e = 0x03;
                g.tick(12); g.set_hl(0x4000);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x47C2); g.pc = 0x3E84; return;
            }
            0x47C2 => {
                g.tick(12);
                g.pc = 0x47CA;
                if g.should_yield() { return; }
                continue;
            }
            0x47C4 => {
                g.tick(12); g.a = g.read8(0xD013);
                g.tick(16); g.push16(0x47CA); g.pc = 0x118B; return;
            }
            0x47CA => {
                g.tick(12); g.set_hl(0x47FA);
                g.tick(16); g.push16(0x47D0); g.pc = 0x3C36; return;
            }
            0x47D0 => {
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.a = g.read8(0xD021);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCFF2);
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x47E4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x47E0;
                if g.should_yield() { return; }
                continue;
            }
            0x47E0 => {
                g.tick(8); g.alu_cp(0x1E);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x47EF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x47E4;
                if g.should_yield() { return; }
                continue;
            }
            0x47E4 => {
                g.tick(12); g.set_hl(0x430A);
                g.tick(8); g.b = 0x3D;
                g.tick(8); g.d = 0x08;
                g.tick(16); g.push16(0x47EE); g.pc = 0x3E84; return;
            }
            0x47EE => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x47EF => {
                g.tick(12); g.set_hl(0x430A);
                g.tick(8); g.b = 0x3D;
                g.tick(8); g.d = 0x0A;
                g.tick(16); g.push16(0x47F9); g.pc = 0x3E84; return;
            }
            0x47F9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x47FF => {
                g.tick(16); g.push16(0x4802); g.pc = 0x7020; return;
            }
            0x4802 => {
                g.tick(16); g.push16(0x4805); g.pc = 0x370F; return;
            }
            0x4805 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x480B;
                if g.should_yield() { return; }
                continue;
            }
            0x480B => {
                g.tick(12); g.set_hl(0x4837);
                g.tick(16); g.push16(0x4811); g.pc = 0x3C36; return;
            }
            0x4811 => {
                g.tick(12); g.set_hl(0xC461);
                g.tick(12); g.set_bc(0x0A0E);
                g.tick(8); g.a = 0x14;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x481F); g.pc = 0x3010; return;
            }
            0x481F => {
                g.tick(12); g.a = g.read8(0xD12D);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4828;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4826;
                if g.should_yield() { return; }
                continue;
            }
            0x4826 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4828 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4811;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x482E;
                if g.should_yield() { return; }
                continue;
            }
            0x482E => {
                g.tick(12); g.set_hl(0xD192);
                g.tick(12); g.set_de(0xCFF9);
                g.tick(16);
                g.pc = 0x4B1E;
                return;
            }
            0x483C => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(16); g.push16(0x4844); g.pc = 0x11C8; return;
            }
            0x4844 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x484B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4846;
                if g.should_yield() { return; }
                continue;
            }
            0x4846 => {
                g.tick(16); g.push16(0x4849); g.pc = 0x11DD; return;
            }
            0x4849 => {
                g.tick(12);
                g.pc = 0x4844;
                if g.should_yield() { return; }
                continue;
            }
            0x484B => {
                g.tick(16); g.push16(0x484E); g.pc = 0x4AFC; return;
            }
            0x484E => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4846;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4850;
                if g.should_yield() { return; }
                continue;
            }
            0x4850 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x485F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4857;
                if g.should_yield() { return; }
                continue;
            }
            0x4857 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(16); g.push16(0x485F); g.pc = 0x5777; return;
            }
            0x485F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(16); g.push16(0x4866); g.pc = 0x0082; return;
            }
            0x4866 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.write8(0xCC2F, g.a);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0xD057);
                g.tick(8); g.b = 0x01;
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x4878); g.pc = 0x3EB4; return;
            }
            0x4878 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12); g.set_hl(0xCCF5);
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x4881); g.pc = 0x3EB4; return;
            }
            0x4881 => {
                g.tick(16); g.push16(0x4884); g.pc = 0x4C10; return;
            }
            0x4884 => {
                g.tick(16); g.push16(0x4887); g.pc = 0x3DF2; return;
            }
            0x4887 => {
                g.tick(16); g.push16(0x488A); g.pc = 0x6FE7; return;
            }
            0x488A => {
                g.tick(16); g.push16(0x488D); g.pc = 0x371B; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_488d(g: &mut Gb) {
    loop {
        match g.pc {
            0x488D => {
                g.tick(16); g.push16(0x4890); g.pc = 0x3E03; return;
            }
            0x4890 => {
                g.tick(16); g.push16(0x4893); g.pc = 0x3DE0; return;
            }
            0x4893 => {
                g.tick(16); g.push16(0x4896); g.pc = 0x4CFB; return;
            }
            0x4896 => {
                g.tick(12); g.set_hl(0xCFE5);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x489C => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x48C7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x48A3;
                if g.should_yield() { return; }
                continue;
            }
            0x48A3 => {
                g.tick(12); g.a = g.read8(0xD058);
                g.tick(8); g.alu_cp(0xE1);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x48C7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x48AA;
                if g.should_yield() { return; }
                continue;
            }
            0x48AA => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x0815);
                g.tick(16); g.push16(0x48B3); g.pc = 0x1692; return;
            }
            0x48B3 => {
                g.tick(16); g.push16(0x48B6); g.pc = 0x6E9E; return;
            }
            0x48B6 => {
                g.tick(8); g.c = 0x28;
                g.tick(16); g.push16(0x48BB); g.pc = 0x372F; return;
            }
            0x48BB => {
                g.tick(12); g.set_hl(0x48E9);
                g.tick(16); g.push16(0x48C1); g.pc = 0x3C36; return;
            }
            0x48C1 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x28);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x48C7;
                if g.should_yield() { return; }
                continue;
            }
            0x48C7 => {
                g.tick(8); g.b = 0x00;
                g.tick(16); g.push16(0x48CC); g.pc = 0x3E05; return;
            }
            0x48CC => {
                g.tick(12); g.set_hl(0x48EE);
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x48D9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x48D6;
                if g.should_yield() { return; }
                continue;
            }
            0x48D6 => {
                g.tick(12); g.set_hl(0x48F3);
                g.pc = 0x48D9;
                if g.should_yield() { return; }
            }
            0x48D9 => {
                g.tick(16); g.push16(0x48DC); g.pc = 0x3C36; return;
            }
            0x48DC => {
                g.tick(12); g.a = g.read8(0xD731);
                g.tick(8);
                g.a = g.a & 0xDF;
                g.tick(12); g.write8(0xD731, g.a);
                g.tick(16); g.push16(0x48E7); g.pc = 0x16DD; return;
            }
            0x48E7 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x48F8 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8); g.push16(g.af());
                g.tick(8);
                g.a = g.a | 0x40;
                g.tick(12); g.write8(0xD72F, g.a);
                g.tick(8); g.b = 0x07;
                g.pc = 0x4903;
                if g.should_yield() { return; }
            }
            0x4903 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.b = 0x06;
                g.pc = 0x4908;
                if g.should_yield() { return; }
            }
            0x4908 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_bc(0x0007);
                g.tick(16); g.push16(0x4911); g.pc = 0x00B1; return;
            }
            0x4911 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0xFFEC);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4908;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4922;
                if g.should_yield() { return; }
                continue;
            }
            0x4922 => {
                g.tick(12); g.set_bc(0x0014);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_de(0x493C);
                g.tick(16); g.push16(0x492C); g.pc = 0x1723; return;
            }
            0x492B => {
                g.tick(4); g.op_rla();
                g.pc = 0x492C;
                if g.should_yield() { return; }
            }
            0x492C => {
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x4931); g.pc = 0x372F; return;
            }
            0x4931 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4903;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4937;
                if g.should_yield() { return; }
                continue;
            }
            0x4937 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD72F, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4944 => {
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x4947;
                if g.should_yield() { return; }
            }
            0x4947 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.b = 0x07;
                g.pc = 0x494B;
                if g.should_yield() { return; }
            }
            0x494B => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x494F;
                if g.should_yield() { return; }
            }
            0x494F => {
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(8); g.alu_cp(0x08);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x495A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4955;
                if g.should_yield() { return; }
                continue;
            }
            0x4955 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x495D;
                if g.should_yield() { return; }
                continue;
            }
            0x495A => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.pc = 0x495D;
                if g.should_yield() { return; }
            }
            0x495D => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x494F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4960;
                if g.should_yield() { return; }
                continue;
            }
            0x4960 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0x0014);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x494B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4968;
                if g.should_yield() { return; }
                continue;
            }
            0x4968 => {
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x496D); g.pc = 0x372F; return;
            }
            0x496D => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4947;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4972;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_4972(g: &mut Gb) {
    loop {
        match g.pc {
            0x4972 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4973 => {
                g.tick(12); g.set_hl(0xD057);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x4984); g.pc = 0x3EB4; return;
            }
            0x4984 => {
                g.tick(12); g.set_hl(0xCCF5);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x498F); g.pc = 0x3EB4; return;
            }
            0x498F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xD064);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xD071, g.a);
                g.tick(12); g.write8(0xCCEF, g.a);
                g.tick(12); g.write8(0xCCF3, g.a);
                g.tick(12); g.set_hl(0xCCF1);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCCDF, g.a);
                g.tick(12); g.set_hl(0xD061);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC3B2);
                g.tick(8); g.a = 0x08;
                g.tick(16); g.push16(0x49B7); g.pc = 0x4944; return;
            }
            0x49B7 => {
                g.tick(16); g.push16(0x49BA); g.pc = 0x7020; return;
            }
            0x49BA => {
                g.tick(16); g.push16(0x49BD); g.pc = 0x370F; return;
            }
            0x49BD => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x49CE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x49C4;
                if g.should_yield() { return; }
                continue;
            }
            0x49C4 => {
                g.tick(12); g.a = g.read8(0xCC3E);
                g.tick(8); g.alu_sub(0x04);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12);
                g.pc = 0x49ED;
                if g.should_yield() { return; }
                continue;
            }
            0x49CE => {
                g.tick(8); g.b = 0xFF;
                g.pc = 0x49D0;
                if g.should_yield() { return; }
            }
            0x49D0 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12); g.a = g.read8(0xCFE7);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x49D0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x49D7;
                if g.should_yield() { return; }
                continue;
            }
            0x49D7 => {
                g.tick(12); g.set_hl(0xD8A3);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x49E5); g.pc = 0x3A74; return;
            }
            0x49E5 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x49D0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x49ED;
                if g.should_yield() { return; }
                continue;
            }
            0x49ED => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD8C4);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x49F9); g.pc = 0x3A74; return;
            }
            0x49F9 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0xD89B);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCFD7, g.a);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(16); g.push16(0x4A12); g.pc = 0x6C87; return;
            }
            0x4A12 => {
                g.tick(12); g.set_hl(0xCFE5);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCCE3, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCCE4, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.a = g.read8(0xD11C);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A8B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A28;
                if g.should_yield() { return; }
                continue;
            }
            0x4A28 => {
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A8B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A2E;
                if g.should_yield() { return; }
                continue;
            }
            0x4A2E => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A8B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A35;
                if g.should_yield() { return; }
                continue;
            }
            0x4A35 => {
                g.tick(12); g.a = g.read8(0xD354);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A8B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A3C;
                if g.should_yield() { return; }
                continue;
            }
            0x4A3C => {
                g.tick(12); g.set_hl(0x4ADE);
                g.tick(16); g.push16(0x4A42); g.pc = 0x3C36; return;
            }
            0x4A42 => {
                g.tick(12); g.set_hl(0xC42C);
                g.tick(12); g.set_bc(0x0801);
                g.tick(8); g.a = 0x14;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x4A50); g.pc = 0x3010; return;
            }
            0x4A50 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A8B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A56;
                if g.should_yield() { return; }
                continue;
            }
            0x4A56 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(16); g.push16(0x4A5E); g.pc = 0x11C8; return;
            }
            0x4A5E => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC26, g.a);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4A82;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A65;
                if g.should_yield() { return; }
                continue;
            }
            0x4A65 => {
                g.tick(12); g.set_hl(0xCC2F);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A79;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A6E;
                if g.should_yield() { return; }
                continue;
            }
            0x4A6E => {
                g.tick(12); g.set_hl(0x52FC);
                g.tick(16); g.push16(0x4A74); g.pc = 0x3C36; return;
            }
            0x4A74 => {
                g.tick(16); g.push16(0x4A77); g.pc = 0x11DD; return;
            }
            0x4A77 => {
                g.tick(12);
                g.pc = 0x4A5E;
                if g.should_yield() { return; }
                continue;
            }
            0x4A79 => {
                g.tick(16); g.push16(0x4A7C); g.pc = 0x4AFC; return;
            }
            0x4A7C => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A74;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A7E;
                if g.should_yield() { return; }
                continue;
            }
            0x4A7E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC26, g.a);
                g.pc = 0x4A82;
                if g.should_yield() { return; }
            }
            0x4A82 => {
                g.tick(16); g.push16(0x4A85); g.pc = 0x3DF2; return;
            }
            0x4A85 => {
                g.tick(16); g.push16(0x4A88); g.pc = 0x6FE7; return;
            }
            0x4A88 => {
                g.tick(16); g.push16(0x4A8B); g.pc = 0x371B; return;
            }
            0x4A8B => {
                g.tick(16); g.push16(0x4A8E); g.pc = 0x0082; return;
            }
            0x4A8E => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x040B);
                g.tick(16); g.push16(0x4A97); g.pc = 0x1692; return;
            }
            0x4A97 => {
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x4A9C); g.pc = 0x3E05; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_4a9c(g: &mut Gb) {
    loop {
        match g.pc {
            0x4A9C => {
                g.tick(16); g.push16(0x4A9F); g.pc = 0x3DE0; return;
            }
            0x4A9F => {
                g.tick(12); g.set_hl(0x4AE3);
                g.tick(16); g.push16(0x4AA5); g.pc = 0x3C36; return;
            }
            0x4AA5 => {
                g.tick(12); g.a = g.read8(0xCFD7);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(16); g.push16(0x4AB1); g.pc = 0x132F; return;
            }
            0x4AB1 => {
                g.tick(12); g.set_de(0x9000);
                g.tick(16); g.push16(0x4AB7); g.pc = 0x143E; return;
            }
            0x4AB7 => {
                g.tick(8); g.a = 0xCF;
                g.tick(8); g.write8(0xFFE1, g.a);
                g.tick(12); g.set_hl(0xC427);
                g.tick(8); g.a = 0x02;
                g.tick(16); g.push16(0x4AC3); g.pc = 0x3EB4; return;
            }
            0x4AC3 => {
                g.tick(12); g.a = g.read8(0xCFD7);
                g.tick(16); g.push16(0x4AC9); g.pc = 0x118B; return;
            }
            0x4AC9 => {
                g.tick(16); g.push16(0x4ACC); g.pc = 0x4EB1; return;
            }
            0x4ACC => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4AD1;
                if g.should_yield() { return; }
                continue;
            }
            0x4AD1 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD057, g.a);
                g.tick(12); g.write8(0xCCF5, g.a);
                g.tick(16); g.push16(0x4ADB); g.pc = 0x370F; return;
            }
            0x4ADB => {
                g.tick(16);
                g.pc = 0x52C1;
                return;
            }
            0x4AE8 => {
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xD16B);
                g.tick(12); g.set_bc(0x002B);
                g.pc = 0x4AF3;
                if g.should_yield() { return; }
            }
            0x4AF3 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4AF3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4AFA;
                if g.should_yield() { return; }
                continue;
            }
            0x4AFA => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4AFC => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD16B);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x4B08); g.pc = 0x3A74; return;
            }
            0x4B08 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4B0B;
                if g.should_yield() { return; }
                continue;
            }
            0x4B0B => {
                g.tick(12); g.a = g.read8(0xD11C);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B17;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B11;
                if g.should_yield() { return; }
                continue;
            }
            0x4B11 => {
                g.tick(12); g.set_hl(0x4B19);
                g.tick(16); g.push16(0x4B17); g.pc = 0x3C36; return;
            }
            0x4B17 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B1E => {
                g.tick(16); g.push16(0x4B21); g.pc = 0x59AC; return;
            }
            0x4B21 => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4BC6;
                    return;
                }
                g.tick(12);
                g.pc = 0x4B24;
                if g.should_yield() { return; }
                continue;
            }
            0x4B24 => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4BC6;
                    return;
                }
                g.tick(12);
                g.pc = 0x4B2C;
                if g.should_yield() { return; }
                continue;
            }
            0x4B2C => {
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4BC6;
                    return;
                }
                g.tick(12);
                g.pc = 0x4B31;
                if g.should_yield() { return; }
                continue;
            }
            0x4B31 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4BC6;
                    return;
                }
                g.tick(12);
                g.pc = 0x4B39;
                if g.should_yield() { return; }
                continue;
            }
            0x4B39 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BB6;
                    return;
                }
                g.tick(8);
                g.pc = 0x4B3F;
                if g.should_yield() { return; }
                continue;
            }
            0x4B3F => {
                g.tick(12); g.a = g.read8(0xD11F);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD11F, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.write8(0xFF8E, g.a);
                g.tick(16); g.push16(0x4B56); g.pc = 0x371B; return;
            }
            0x4B56 => {
                g.tick(12); g.set_de(0xFF97);
                g.tick(12); g.set_hl(0xFF8D);
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x4B61); g.pc = 0x3A7B; return;
            }
            0x4B61 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4BC6;
                    return;
                }
                g.tick(8);
                g.pc = 0x4B63;
                if g.should_yield() { return; }
                continue;
            }
            0x4B63 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.a = 0x20;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x4B6D); g.pc = 0x38A5; return;
            }
            0x4B6D => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(8); g.write8(0xFF95, g.a);
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.a = g.read8(0xFF8D);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF8E);
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BC6;
                    return;
                }
                g.tick(8);
                g.pc = 0x4B85;
                if g.should_yield() { return; }
                continue;
            }
            0x4B85 => {
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.b = 0x02;
                g.tick(16); g.push16(0x4B8C); g.pc = 0x38B2; return;
            }
            0x4B8C => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BC6;
                    return;
                }
                g.tick(8);
                g.pc = 0x4B91;
                if g.should_yield() { return; }
                continue;
            }
            0x4B91 => {
                g.tick(12); g.a = g.read8(0xD11F);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x4B95;
                if g.should_yield() { return; }
            }
            0x4B95 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BA3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B98;
                if g.should_yield() { return; }
                continue;
            }
            0x4B98 => {
                g.tick(8); g.b = 0x1E;
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.write8(0xFF98, g.a);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4BC6;
                    return;
                }
                g.tick(8);
                g.pc = 0x4BA1;
                if g.should_yield() { return; }
                continue;
            }
            0x4BA1 => {
                g.tick(12);
                g.pc = 0x4B95;
                if g.should_yield() { return; }
                continue;
            }
            0x4BA3 => {
                g.tick(16); g.push16(0x4BA6); g.pc = 0x7027; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_4ba6(g: &mut Gb) {
    loop {
        match g.pc {
            0x4BA6 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4BC6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BAC;
                if g.should_yield() { return; }
                continue;
            }
            0x4BAC => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(12); g.set_hl(0x4C01);
                g.tick(12);
                g.pc = 0x4BB9;
                if g.should_yield() { return; }
                continue;
            }
            0x4BB6 => {
                g.tick(12); g.set_hl(0x4C06);
                g.pc = 0x4BB9;
                if g.should_yield() { return; }
            }
            0x4BB9 => {
                g.tick(16); g.push16(0x4BBC); g.pc = 0x3C36; return;
            }
            0x4BBC => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD11E, g.a);
                g.tick(16); g.push16(0x4BC4); g.pc = 0x370F; return;
            }
            0x4BC4 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4BC6 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                g.tick(8); g.a = 0x02;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BEB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BCF;
                if g.should_yield() { return; }
                continue;
            }
            0x4BCF => {
                g.tick(16); g.push16(0x4BD2); g.pc = 0x370F; return;
            }
            0x4BD2 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(8); g.a = 0x0F;
                g.tick(12); g.write8(0xCC2E, g.a);
                g.tick(16); g.push16(0x4BDE); g.pc = 0x5777; return;
            }
            0x4BDE => {
                g.tick(16); g.push16(0x4BE1); g.pc = 0x371B; return;
            }
            0x4BE1 => {
                g.tick(12); g.a = g.read8(0xCC3E);
                g.tick(8); g.alu_cp(0x0F);
                g.tick(8); g.a = 0x02;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BEB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BEA;
                if g.should_yield() { return; }
                continue;
            }
            0x4BEA => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.pc = 0x4BEB;
                if g.should_yield() { return; }
            }
            0x4BEB => {
                g.tick(12); g.write8(0xCF0B, g.a);
                g.tick(8); g.a = 0x97;
                g.tick(16); g.push16(0x4BF3); g.pc = 0x3736; return;
            }
            0x4BF3 => {
                g.tick(12); g.set_hl(0x4C0B);
                g.tick(16); g.push16(0x4BF9); g.pc = 0x3C36; return;
            }
            0x4BF9 => {
                g.tick(16); g.push16(0x4BFC); g.pc = 0x373E; return;
            }
            0x4BFC => {
                g.tick(16); g.push16(0x4BFF); g.pc = 0x370F; return;
            }
            0x4BFF => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C10 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_bc(0x002C);
                g.tick(12); g.set_hl(0xD16A);
                g.tick(16); g.push16(0x4C1C); g.pc = 0x3A74; return;
            }
            0x4C1C => {
                g.tick(12); g.set_de(0xD013);
                g.tick(12); g.set_bc(0x000C);
                g.tick(16); g.push16(0x4C25); g.pc = 0x00B1; return;
            }
            0x4C25 => {
                g.tick(12); g.set_bc(0x000F);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_de(0xD01F);
                g.tick(12); g.set_bc(0x0002);
                g.tick(16); g.push16(0x4C32); g.pc = 0x00B1; return;
            }
            0x4C32 => {
                g.tick(12); g.set_de(0xD02C);
                g.tick(12); g.set_bc(0x0004);
                g.tick(16); g.push16(0x4C3B); g.pc = 0x00B1; return;
            }
            0x4C3B => {
                g.tick(12); g.set_de(0xD021);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x4C44); g.pc = 0x00B1; return;
            }
            0x4C44 => {
                g.tick(12); g.a = g.read8(0xCFD8);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(16); g.push16(0x4C4D); g.pc = 0x132F; return;
            }
            0x4C4D => {
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(16); g.push16(0x4C56); g.pc = 0x3A6A; return;
            }
            0x4C56 => {
                g.tick(12); g.set_de(0xD008);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x4C5F); g.pc = 0x00B1; return;
            }
            0x4C5F => {
                g.tick(12); g.set_hl(0xD021);
                g.tick(12); g.set_de(0xCD0F);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x4C6B); g.pc = 0x00B1; return;
            }
            0x4C6B => {
                g.tick(16); g.push16(0x4C6E); g.pc = 0x6EA6; return;
            }
            0x4C6E => {
                g.tick(16); g.push16(0x4C71); g.pc = 0x6FA5; return;
            }
            0x4C71 => {
                g.tick(8); g.a = 0x07;
                g.tick(8); g.b = 0x08;
                g.tick(12); g.set_hl(0xCD1A);
                g.pc = 0x4C78;
                if g.should_yield() { return; }
            }
            0x4C78 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C78;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C7C;
                if g.should_yield() { return; }
                continue;
            }
            0x4C7C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C7D => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_bc(0x002C);
                g.tick(12); g.set_hl(0xD8A3);
                g.tick(16); g.push16(0x4C89); g.pc = 0x3A74; return;
            }
            0x4C89 => {
                g.tick(12); g.set_de(0xCFE4);
                g.tick(12); g.set_bc(0x000C);
                g.tick(16); g.push16(0x4C92); g.pc = 0x00B1; return;
            }
            0x4C92 => {
                g.tick(12); g.set_bc(0x000F);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_de(0xCFF0);
                g.tick(12); g.set_bc(0x0002);
                g.tick(16); g.push16(0x4C9F); g.pc = 0x00B1; return;
            }
            0x4C9F => {
                g.tick(12); g.set_de(0xCFFD);
                g.tick(12); g.set_bc(0x0004);
                g.tick(16); g.push16(0x4CA8); g.pc = 0x00B1; return;
            }
            0x4CA8 => {
                g.tick(12); g.set_de(0xCFF2);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x4CB1); g.pc = 0x00B1; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_4cb1(g: &mut Gb) {
    loop {
        match g.pc {
            0x4CB1 => {
                g.tick(12); g.a = g.read8(0xCFE4);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(16); g.push16(0x4CBA); g.pc = 0x132F; return;
            }
            0x4CBA => {
                g.tick(12); g.set_hl(0xD9ED);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x4CC3); g.pc = 0x3A6A; return;
            }
            0x4CC3 => {
                g.tick(12); g.set_de(0xCFD9);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x4CCC); g.pc = 0x00B1; return;
            }
            0x4CCC => {
                g.tick(12); g.set_hl(0xCFF2);
                g.tick(12); g.set_de(0xCD23);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x4CD8); g.pc = 0x00B1; return;
            }
            0x4CD8 => {
                g.tick(16); g.push16(0x4CDB); g.pc = 0x6EAA; return;
            }
            0x4CDB => {
                g.tick(12); g.set_hl(0xD0B8);
                g.tick(12); g.set_de(0xD001);
                g.tick(8); g.b = 0x05;
                g.pc = 0x4CE3;
                if g.should_yield() { return; }
            }
            0x4CE3 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CE3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CE9;
                if g.should_yield() { return; }
                continue;
            }
            0x4CE9 => {
                g.tick(8); g.a = 0x07;
                g.tick(8); g.b = 0x08;
                g.tick(12); g.set_hl(0xCD2E);
                g.pc = 0x4CF0;
                if g.should_yield() { return; }
            }
            0x4CF0 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CF0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CF4;
                if g.should_yield() { return; }
                continue;
            }
            0x4CF4 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.write8(0xCFE7, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4CFB => {
                g.tick(12); g.set_hl(0x40E5);
                g.tick(8); g.b = 0x3D;
                g.tick(16); g.push16(0x4D03); g.pc = 0x3E84; return;
            }
            0x4D03 => {
                g.tick(12); g.set_hl(0xCFE5);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4D0E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4D0B;
                if g.should_yield() { return; }
                continue;
            }
            0x4D0B => {
                g.tick(16); g.push16(0x4D0E); g.pc = 0x4EB1; return;
            }
            0x4D0E => {
                g.tick(16); g.push16(0x4D11); g.pc = 0x4E25; return;
            }
            0x4D11 => {
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x4D16); g.pc = 0x3EB4; return;
            }
            0x4D16 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFE1, g.a);
                g.tick(12); g.set_hl(0xCC2D);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(12); g.write8(0xD05A, g.a);
                g.tick(12); g.write8(0xCFD1, g.a);
                g.tick(12); g.set_hl(0xCCF1);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD05F);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xD06C, g.a);
                g.tick(12); g.write8(0xCCEE, g.a);
                g.tick(12); g.write8(0xCCF7, g.a);
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x4D42); g.pc = 0x3E05; return;
            }
            0x4D42 => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x4E18);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x4D4F); g.pc = 0x3E84; return;
            }
            0x4D4F => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4D64;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D51;
                if g.should_yield() { return; }
                continue;
            }
            0x4D51 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(8); g.a = 0xC3;
                g.tick(16); g.push16(0x4D5A); g.pc = 0x7093; return;
            }
            0x4D5A => {
                g.tick(12); g.set_hl(0xC480);
                g.tick(8); g.a = 0x02;
                g.tick(16); g.push16(0x4D62); g.pc = 0x3EB4; return;
            }
            0x4D62 => {
                g.tick(12);
                g.pc = 0x4D8B;
                if g.should_yield() { return; }
                continue;
            }
            0x4D64 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0x429F);
                g.tick(8); g.b = 0x3D;
                g.tick(16); g.push16(0x4D73); g.pc = 0x3E84; return;
            }
            0x4D73 => {
                g.tick(12); g.set_hl(0x50D0);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x4D7B); g.pc = 0x3E84; return;
            }
            0x4D7B => {
                g.tick(8); g.e = 0x24;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4D81;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D7F;
                if g.should_yield() { return; }
                continue;
            }
            0x4D7F => {
                g.tick(8); g.e = 0x0A;
                g.pc = 0x4D81;
                if g.should_yield() { return; }
            }
            0x4D81 => {
                g.tick(12); g.set_hl(0x4000);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x4D89); g.pc = 0x3E84; return;
            }
            0x4D89 => {
                g.tick(12);
                g.pc = 0x4D91;
                if g.should_yield() { return; }
                continue;
            }
            0x4D8B => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(16); g.push16(0x4D91); g.pc = 0x118B; return;
            }
            0x4D91 => {
                g.tick(16); g.push16(0x4D94); g.pc = 0x7020; return;
            }
            0x4D94 => {
                g.tick(16);
                g.pc = 0x370F;
                return;
            }
            0x4D97 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0x4E18);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x4DA9); g.pc = 0x3E84; return;
            }
            0x4DA9 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCF91, g.a);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4DF2;
                    return;
                }
                g.tick(8);
                g.pc = 0x4DB0;
                if g.should_yield() { return; }
                continue;
            }
            0x4DB0 => {
                g.tick(12); g.set_hl(0xC405);
                g.tick(12); g.set_bc(0x0707);
                g.tick(16); g.push16(0x4DB9); g.pc = 0x1692; return;
            }
            0x4DB9 => {
                g.tick(12); g.set_hl(0xC42F);
                g.tick(12); g.set_bc(0x0505);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6C, g.a);
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(16); g.push16(0x4DCA); g.pc = 0x3EB4; return;
            }
            0x4DCA => {
                g.tick(8); g.c = 0x04;
                g.tick(16); g.push16(0x4DCF); g.pc = 0x372F; return;
            }
            0x4DCF => {
                g.tick(16); g.push16(0x4DD2); g.pc = 0x4DFE; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_4dd2(g: &mut Gb) {
    loop {
        match g.pc {
            0x4DD2 => {
                g.tick(12); g.set_hl(0xC458);
                g.tick(12); g.set_bc(0x0303);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD6C, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(16); g.push16(0x4DE5); g.pc = 0x3EB4; return;
            }
            0x4DE5 => {
                g.tick(16); g.push16(0x4DE8); g.pc = 0x3DDB; return;
            }
            0x4DE8 => {
                g.tick(16); g.push16(0x4DEB); g.pc = 0x4DFE; return;
            }
            0x4DEB => {
                g.tick(8); g.a = 0x4C;
                g.tick(12); g.write8(0xC481, g.a);
                g.tick(12);
                g.pc = 0x4DFE;
                if g.should_yield() { return; }
                continue;
            }
            0x4DF2 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(12); g.set_hl(0x5349);
                g.tick(8); g.b = 0x1E;
                g.tick(16); g.push16(0x4DFD); g.pc = 0x3E84; return;
            }
            0x4DFD => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4DFE => {
                g.tick(12); g.set_hl(0xC405);
                g.tick(12); g.set_bc(0x0707);
                g.tick(16); g.push16(0x4E07); g.pc = 0x1692; return;
            }
            0x4E07 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E08 => {
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(12); g.set_hl(0xD16B);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x4E14); g.pc = 0x3A74; return;
            }
            0x4E14 => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_hl(0xD014);
                g.tick(12); g.set_bc(0x0004);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x4E1F => {
                g.tick(16); g.push16(0x4E22); g.pc = 0x4E25; return;
            }
            0x4E22 => {
                g.tick(16);
                g.pc = 0x4EB1;
                if g.should_yield() { return; }
                continue;
            }
            0x4E25 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xC435);
                g.tick(12); g.set_bc(0x050B);
                g.tick(16); g.push16(0x4E31); g.pc = 0x1692; return;
            }
            0x4E31 => {
                g.tick(12); g.set_hl(0x69A3);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x4E39); g.pc = 0x3E84; return;
            }
            0x4E39 => {
                g.tick(12); g.set_hl(0xC466);
                g.tick(8); g.write8(g.hl(), 0x73);
                g.tick(12); g.set_de(0xD008);
                g.tick(12); g.set_hl(0xC436);
                g.tick(16); g.push16(0x4E47); g.pc = 0x4F61; return;
            }
            0x4E47 => {
                g.tick(16); g.push16(0x4E4A); g.pc = 0x1723; return;
            }
            0x4E4A => {
                g.tick(12); g.set_hl(0xD013);
                g.tick(12); g.set_de(0xCF97);
                g.tick(12); g.set_bc(0x000C);
                g.tick(16); g.push16(0x4E56); g.pc = 0x00B1; return;
            }
            0x4E56 => {
                g.tick(12); g.set_hl(0xD021);
                g.tick(12); g.set_de(0xCFB8);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x4E62); g.pc = 0x00B1; return;
            }
            0x4E62 => {
                g.tick(12); g.set_hl(0xC44E);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.set_de(0xCF9B);
                g.tick(16); g.push16(0x4E6D); g.pc = 0x12F3; return;
            }
            0x4E6D => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E73;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E70;
                if g.should_yield() { return; }
                continue;
            }
            0x4E70 => {
                g.tick(16); g.push16(0x4E73); g.pc = 0x1303; return;
            }
            0x4E73 => {
                g.tick(12); g.a = g.read8(0xCF97);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.set_hl(0xC45E);
                g.tick(8); g.a = 0x5F;
                g.tick(16); g.push16(0x4E81); g.pc = 0x3EB4; return;
            }
            0x4E81 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xCF1C);
                g.tick(16); g.push16(0x4E8B); g.pc = 0x4F55; return;
            }
            0x4E8B => {
                g.tick(12); g.set_hl(0xD014);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E9E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E92;
                if g.should_yield() { return; }
                continue;
            }
            0x4E92 => {
                g.tick(12); g.a = g.read8(0xCCF6);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4E97;
                if g.should_yield() { return; }
                continue;
            }
            0x4E97 => {
                g.tick(12); g.a = g.read8(0xCF1C);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EAB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E9E;
                if g.should_yield() { return; }
                continue;
            }
            0x4E9E => {
                g.tick(12); g.set_hl(0xD082);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                g.tick(8); g.write8(g.hl(), 0x00);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4EA6;
                if g.should_yield() { return; }
                continue;
            }
            0x4EA6 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC02A, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4EAB => {
                g.tick(12); g.set_hl(0xD082);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4EB1 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x040C);
                g.tick(16); g.push16(0x4EBD); g.pc = 0x1692; return;
            }
            0x4EBD => {
                g.tick(12); g.set_hl(0x69BA);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x4EC5); g.pc = 0x3E84; return;
            }
            0x4EC5 => {
                g.tick(12); g.set_de(0xCFD9);
                g.tick(12); g.set_hl(0xC3A1);
                g.tick(16); g.push16(0x4ECE); g.pc = 0x4F61; return;
            }
            0x4ECE => {
                g.tick(16); g.push16(0x4ED1); g.pc = 0x1723; return;
            }
            0x4ED1 => {
                g.tick(12); g.set_hl(0xC3B8);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.set_de(0xCFE8);
                g.tick(16); g.push16(0x4EDC); g.pc = 0x12F3; return;
            }
            0x4EDC => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EE8;
                    return;
                }
                g.tick(8);
                g.pc = 0x4EDF;
                if g.should_yield() { return; }
                continue;
            }
            0x4EDF => {
                g.tick(12); g.a = g.read8(0xCFF2);
                g.tick(12); g.write8(0xCFB8, g.a);
                g.tick(16); g.push16(0x4EE8); g.pc = 0x1303; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

