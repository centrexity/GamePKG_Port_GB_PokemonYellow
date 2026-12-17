// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x3D (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_3d_5647(g: &mut Gb) {
    loop {
        match g.pc {
            0x5647 => {
                g.tick(8); g.a = 0x05;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x564A => {
                g.tick(12); g.set_hl(0x57D5);
                g.tick(16); g.push16(0x5650); g.pc = 0x3C36; return;
            }
            0x5650 => {
                g.tick(8); g.a = 0x06;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5653 => {
                g.tick(12); g.set_hl(0x57DA);
                g.tick(16); g.push16(0x5659); g.pc = 0x3C36; return;
            }
            0x5659 => {
                g.tick(8); g.a = 0x07;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x565C => {
                g.tick(12); g.set_hl(0x57DF);
                g.tick(16); g.push16(0x5662); g.pc = 0x3C36; return;
            }
            0x5662 => {
                g.tick(8); g.a = 0x08;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5665 => {
                g.tick(12); g.set_hl(0x57E4);
                g.tick(16); g.push16(0x566B); g.pc = 0x3C36; return;
            }
            0x566B => {
                g.tick(8); g.a = 0x09;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x566E => {
                g.tick(12); g.set_hl(0x57E9);
                g.tick(16); g.push16(0x5674); g.pc = 0x3C36; return;
            }
            0x5674 => {
                g.tick(8); g.a = 0x0A;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5677 => {
                g.tick(12); g.set_hl(0x57EE);
                g.tick(16); g.push16(0x567D); g.pc = 0x3C36; return;
            }
            0x567D => {
                g.tick(8); g.a = 0x0B;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5680 => {
                g.tick(12); g.set_hl(0x57F3);
                g.tick(16); g.push16(0x5686); g.pc = 0x3C36; return;
            }
            0x5686 => {
                g.tick(8); g.a = 0x0C;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5689 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x568A;
                if g.should_yield() { return; }
            }
            0x568A => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x5692); g.pc = 0x2E93; return;
            }
            0x5692 => {
                g.tick(12); g.set_hl(0x57F8);
                g.tick(16); g.push16(0x5698); g.pc = 0x3C36; return;
            }
            0x5698 => {
                g.tick(8); g.a = 0x0D;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x569B => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x56A4); g.pc = 0x2E93; return;
            }
            0x56A4 => {
                g.tick(12); g.set_hl(0x57FD);
                g.tick(16); g.push16(0x56AA); g.pc = 0x3C36; return;
            }
            0x56AA => {
                g.tick(8); g.a = 0x0E;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56AD => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x56B4); g.pc = 0x2E93; return;
            }
            0x56B4 => {
                g.tick(12); g.set_hl(0x5802);
                g.tick(16); g.push16(0x56BA); g.pc = 0x3C36; return;
            }
            0x56BA => {
                g.tick(8); g.a = 0x0F;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56BD => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xC47D);
                g.tick(12); g.set_bc(0x0612);
                g.tick(16); g.push16(0x56C9); g.pc = 0x1692; return;
            }
            0x56C9 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x56E6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56D0;
                if g.should_yield() { return; }
                continue;
            }
            0x56D0 => {
                g.tick(12); g.set_hl(0x56EE);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_hl(0xC491);
                g.tick(16); g.push16(0x56E6); g.pc = 0x1723; return;
            }
            0x56E6 => {
                g.tick(16); g.push16(0x56E9); g.pc = 0x3DDB; return;
            }
            0x56E9 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x580C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD357, g.a);
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5A16);
                g.tick(16); g.push16(0x581B); g.pc = 0x3C36; return;
            }
            0x581B => {
                g.tick(16); g.push16(0x581E); g.pc = 0x370F; return;
            }
            0x581E => {
                g.tick(12); g.set_hl(0x5A02);
                g.tick(16); g.push16(0x5824); g.pc = 0x3C36; return;
            }
            0x5824 => {
                g.tick(12); g.set_hl(0xC3E1);
                g.tick(12); g.set_bc(0x080D);
                g.tick(16); g.push16(0x582D); g.pc = 0x16F0; return;
            }
            0x582D => {
                g.tick(16); g.push16(0x5830); g.pc = 0x231C; return;
            }
            0x5830 => {
                g.tick(12); g.set_hl(0xC40B);
                g.tick(12); g.set_de(0x5A17);
                g.tick(16); g.push16(0x5839); g.pc = 0x1723; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3d_5839(g: &mut Gb) {
    loop {
        match g.pc {
            0x5839 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD37, g.a);
                g.tick(12); g.write8(0xD72C, g.a);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.set_hl(0xCC24);
                g.tick(8); g.a = 0x05;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x06;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.a = 0x03;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x5855;
                if g.should_yield() { return; }
            }
            0x5855 => {
                g.tick(16); g.push16(0x5858); g.pc = 0x3AAB; return;
            }
            0x5858 => {
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x586B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5864;
                if g.should_yield() { return; }
                continue;
            }
            0x5864 => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x586B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5868;
                if g.should_yield() { return; }
                continue;
            }
            0x5868 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.b = 0x08;
                g.pc = 0x586B;
                if g.should_yield() { return; }
            }
            0x586B => {
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.alu_add(0xD0);
                g.tick(12); g.write8(0xCC42, g.a);
                g.tick(12); g.write8(0xCC43, g.a);
                g.pc = 0x5874;
                if g.should_yield() { return; }
            }
            0x5874 => {
                g.tick(16); g.push16(0x5877); g.pc = 0x20A3; return;
            }
            0x5877 => {
                g.tick(12); g.a = g.read8(0xCC3D);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_and(0xF0);
                g.tick(8); g.alu_cp(0xD0);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x588B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5881;
                if g.should_yield() { return; }
                continue;
            }
            0x5881 => {
                g.tick(12); g.a = g.read8(0xCC3E);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_and(0xF0);
                g.tick(8); g.alu_cp(0xD0);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5874;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x588B;
                if g.should_yield() { return; }
                continue;
            }
            0x588B => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_and(0x0C);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5899;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5890;
                if g.should_yield() { return; }
                continue;
            }
            0x5890 => {
                g.tick(12); g.a = g.read8(0xCC42);
                g.tick(8); g.alu_and(0x0C);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5855;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5897;
                if g.should_yield() { return; }
                continue;
            }
            0x5897 => {
                g.tick(12);
                g.pc = 0x58B4;
                if g.should_yield() { return; }
                continue;
            }
            0x5899 => {
                g.tick(12); g.a = g.read8(0xCC42);
                g.tick(8); g.alu_and(0x0C);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58A6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58A0;
                if g.should_yield() { return; }
                continue;
            }
            0x58A0 => {
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58B4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58A6;
                if g.should_yield() { return; }
                continue;
            }
            0x58A6 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCC42, g.a);
                g.tick(8); g.alu_and(0x03);
                g.tick(12); g.write8(0xCC26, g.a);
                g.pc = 0x58B4;
                if g.should_yield() { return; }
            }
            0x58B4 => {
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58C4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58BA;
                if g.should_yield() { return; }
                continue;
            }
            0x58BA => {
                g.tick(16); g.push16(0x58BD); g.pc = 0x1E64; return;
            }
            0x58BD => {
                g.tick(16); g.push16(0x58C0); g.pc = 0x1E64; return;
            }
            0x58C0 => {
                g.tick(8); g.a = 0x81;
                g.tick(8); g.write8(0xFF02, g.a);
                g.pc = 0x58C4;
                if g.should_yield() { return; }
            }
            0x58C4 => {
                g.tick(8); g.b = 0x7F;
                g.tick(8); g.c = 0x7F;
                g.tick(8); g.d = 0x7F;
                g.tick(8); g.e = 0xEC;
                g.tick(12); g.a = g.read8(0xCC42);
                g.tick(8); g.alu_and(0x08);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58EA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58D3;
                if g.should_yield() { return; }
                continue;
            }
            0x58D3 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5963;
                    return;
                }
                g.tick(12);
                g.pc = 0x58DB;
                if g.should_yield() { return; }
                continue;
            }
            0x58DB => {
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58EA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58E3;
                if g.should_yield() { return; }
                continue;
            }
            0x58E3 => {
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58EA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58E8;
                if g.should_yield() { return; }
                continue;
            }
            0x58E8 => {
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.pc = 0x58EA;
                if g.should_yield() { return; }
            }
            0x58EA => {
                g.tick(16); g.push16(0x58ED); g.pc = 0x59EC; return;
            }
            0x58ED => {
                g.tick(16); g.push16(0x58F0); g.pc = 0x371B; return;
            }
            0x58F0 => {
                g.tick(12); g.a = g.read8(0xCC42);
                g.tick(8); g.alu_and(0x08);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5948;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58F7;
                if g.should_yield() { return; }
                continue;
            }
            0x58F7 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5948;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58FE;
                if g.should_yield() { return; }
                continue;
            }
            0x58FE => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD6FF, g.a);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = 0xF0;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x590C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x590A;
                if g.should_yield() { return; }
                continue;
            }
            0x590A => {
                g.tick(8); g.a = 0xEF;
                g.pc = 0x590C;
                if g.should_yield() { return; }
            }
            0x590C => {
                g.tick(12); g.write8(0xD72C, g.a);
                g.tick(12); g.set_hl(0x5A07);
                g.tick(16); g.push16(0x5915); g.pc = 0x3C36; return;
            }
            0x5915 => {
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x591A); g.pc = 0x372F; return;
            }
            0x591A => {
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD07B);
                g.tick(12); g.write8(0xD719, g.a);
                g.tick(12); g.set_hl(0x6042);
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x592D); g.pc = 0x3E84; return;
            }
            0x592D => {
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x5932); g.pc = 0x372F; return;
            }
            0x5932 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC34, g.a);
                g.tick(12); g.write8(0xCC42, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD12A, g.a);
                g.tick(12); g.write8(0xCC47, g.a);
                g.tick(12); g.set_hl(0x5CE4);
                g.tick(8); g.b = 0x01;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x5948 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC34, g.a);
                g.tick(16); g.push16(0x594F); g.pc = 0x3DDB; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3d_594f(g: &mut Gb) {
    loop {
        match g.pc {
            0x594F => {
                g.tick(12); g.set_hl(0x71AC);
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x5957); g.pc = 0x3E84; return;
            }
            0x5957 => {
                g.tick(12); g.set_hl(0x5A0C);
                g.tick(16); g.push16(0x595D); g.pc = 0x3C36; return;
            }
            0x595D => {
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5963 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5974;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5969;
                if g.should_yield() { return; }
                continue;
            }
            0x5969 => {
                g.tick(8); g.b = 0x7F;
                g.tick(8); g.c = 0x7F;
                g.tick(8); g.d = 0xEC;
                g.tick(8); g.e = 0x7F;
                g.tick(16); g.push16(0x5974); g.pc = 0x59EC; return;
            }
            0x5974 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCEE9, g.a);
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCC3E, g.a);
                g.tick(8); g.a = 0x0B;
                g.tick(12); g.write8(0xCC42, g.a);
                g.tick(8); g.b = 0x78;
                g.pc = 0x5984;
                if g.should_yield() { return; }
            }
            0x5984 => {
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(16); g.push16(0x598B); g.pc = 0x1E64; return;
                }
                g.tick(12);
                g.pc = 0x598B;
                if g.should_yield() { return; }
                continue;
            }
            0x598B => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59B2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x598E;
                if g.should_yield() { return; }
                continue;
            }
            0x598E => {
                g.tick(16); g.push16(0x5991); g.pc = 0x211F; return;
            }
            0x5991 => {
                g.tick(16); g.push16(0x5994); g.pc = 0x1E64; return;
            }
            0x5994 => {
                g.tick(12); g.a = g.read8(0xCC3E);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5984;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x599A;
                if g.should_yield() { return; }
                continue;
            }
            0x599A => {
                g.tick(8); g.b = 0x0F;
                g.pc = 0x599C;
                if g.should_yield() { return; }
            }
            0x599C => {
                g.tick(16); g.push16(0x599F); g.pc = 0x1E64; return;
            }
            0x599F => {
                g.tick(16); g.push16(0x59A2); g.pc = 0x211F; return;
            }
            0x59A2 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x599C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59A5;
                if g.should_yield() { return; }
                continue;
            }
            0x59A5 => {
                g.tick(8); g.b = 0x0F;
                g.pc = 0x59A7;
                if g.should_yield() { return; }
            }
            0x59A7 => {
                g.tick(16); g.push16(0x59AA); g.pc = 0x1E64; return;
            }
            0x59AA => {
                g.tick(16); g.push16(0x59AD); g.pc = 0x2149; return;
            }
            0x59AD => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59A7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59B0;
                if g.should_yield() { return; }
                continue;
            }
            0x59B0 => {
                g.tick(12);
                g.pc = 0x59D6;
                if g.should_yield() { return; }
                continue;
            }
            0x59B2 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC47, g.a);
                g.tick(12); g.write8(0xCC48, g.a);
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59CD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59BF;
                if g.should_yield() { return; }
                continue;
            }
            0x59BF => {
                g.tick(8); g.b = 0x7F;
                g.tick(8); g.c = 0x7F;
                g.tick(8); g.d = 0x7F;
                g.tick(8); g.e = 0xEC;
                g.tick(16); g.push16(0x59CA); g.pc = 0x59EC; return;
            }
            0x59CA => {
                g.tick(16);
                g.pc = 0x5948;
                return;
            }
            0x59CD => {
                g.tick(12); g.set_hl(0x5A11);
                g.tick(16); g.push16(0x59D3); g.pc = 0x3C36; return;
            }
            0x59D3 => {
                g.tick(16);
                g.pc = 0x5948;
                return;
            }
            0x59D6 => {
                g.tick(8); g.b = 0x7F;
                g.tick(8); g.c = 0x7F;
                g.tick(8); g.d = 0xEC;
                g.tick(8); g.e = 0x7F;
                g.tick(16); g.push16(0x59E1); g.pc = 0x59EC; return;
            }
            0x59E1 => {
                g.tick(16); g.push16(0x59E4); g.pc = 0x531B; return;
            }
            0x59E4 => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5948;
                    return;
                }
                g.tick(12);
                g.pc = 0x59E7;
                if g.should_yield() { return; }
                continue;
            }
            0x59E7 => {
                g.tick(8); g.a = 0xF0;
                g.tick(16);
                g.pc = 0x590C;
                return;
            }
            0x59EC => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xC40A, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xC432, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xC45A, g.a);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12); g.write8(0xC482, g.a);
                g.tick(8); g.c = 0x28;
                g.tick(16); g.push16(0x5A01); g.pc = 0x372F; return;
            }
            0x5A01 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B06 => {
                g.tick(12); g.set_hl(0xD727);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5B17);
                g.tick(16); g.push16(0x5B11); g.pc = 0x3C36; return;
            }
            0x5B11 => {
                g.tick(12); g.set_hl(0x5B28);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x5B1C => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(16); g.push16(0x5B22); g.pc = 0x118B; return;
            }
            0x5B22 => {
                g.tick(16); g.push16(0x5B25); g.pc = 0x3DDB; return;
            }
            0x5B25 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3d_5b2d(g: &mut Gb) {
    loop {
        match g.pc {
            0x5B2D => {
                g.tick(12); g.set_hl(0xD727);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD731);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B59;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B39;
                if g.should_yield() { return; }
                continue;
            }
            0x5B39 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0xA2);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5B3F;
                if g.should_yield() { return; }
                continue;
            }
            0x5B3F => {
                g.tick(12); g.a = g.read8(0xD880);
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5B47;
                if g.should_yield() { return; }
                continue;
            }
            0x5B47 => {
                g.tick(12); g.set_hl(0x5B64);
                g.tick(16); g.push16(0x5B4D); g.pc = 0x34BC; return;
            }
            0x5B4D => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5B4E;
                if g.should_yield() { return; }
                continue;
            }
            0x5B4E => {
                g.tick(12); g.set_hl(0xD727);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5B67);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x5B59 => {
                g.tick(12); g.set_hl(0xD727);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5B6C);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x5B71 => {
                g.tick(12); g.a = g.read8(0xCF95);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.d = 0x32;
                g.tick(8); g.a = 0x1C;
                g.tick(4); let v_t = g.l; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B87;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B80;
                if g.should_yield() { return; }
                continue;
            }
            0x5B80 => {
                g.tick(8); g.a = 0xD3;
                g.tick(4); let v_t = g.h; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B87;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B85;
                if g.should_yield() { return; }
                continue;
            }
            0x5B85 => {
                g.tick(8); g.d = 0x14;
                g.pc = 0x5B87;
                if g.should_yield() { return; }
            }
            0x5B87 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B9D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B8E;
                if g.should_yield() { return; }
                continue;
            }
            0x5B8E => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5BB7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5B97;
                if g.should_yield() { return; }
                continue;
            }
            0x5B97 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x5B98;
                if g.should_yield() { return; }
            }
            0x5B98 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B8E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B9D;
                if g.should_yield() { return; }
                continue;
            }
            0x5B9D => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BD8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BA2;
                if g.should_yield() { return; }
                continue;
            }
            0x5BA2 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCF95);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(16);
                g.pc = 0x5BD7;
                if g.should_yield() { return; }
                continue;
            }
            0x5BB7 => {
                g.tick(12); g.a = g.read8(0xCF95);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.alu_cp(0x64);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5BD5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5BC2;
                if g.should_yield() { return; }
                continue;
            }
            0x5BC2 => {
                g.tick(8); g.alu_sub(0x63);
                g.tick(12); g.write8(0xCF95, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BD1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BCB;
                if g.should_yield() { return; }
                continue;
            }
            0x5BCB => {
                g.tick(8); g.a = 0x63;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(16);
                g.pc = 0x5B98;
                if g.should_yield() { return; }
                continue;
            }
            0x5BD1 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12);
                g.pc = 0x5BD8;
                if g.should_yield() { return; }
                continue;
            }
            0x5BD5 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x5BD7;
                if g.should_yield() { return; }
            }
            0x5BD7 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.pc = 0x5BD8;
                if g.should_yield() { return; }
            }
            0x5BD8 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCF95, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5BE1 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5BEC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BEB;
                if g.should_yield() { return; }
                continue;
            }
            0x5BEB => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x5BEC;
                if g.should_yield() { return; }
            }
            0x5BEC => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCF95);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(12); g.write8(0xCF96, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C22;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BFA;
                if g.should_yield() { return; }
                continue;
            }
            0x5BFA => {
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.pc = 0x5BFE;
                if g.should_yield() { return; }
            }
            0x5BFE => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BFE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C05;
                if g.should_yield() { return; }
                continue;
            }
            0x5C05 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC36, g.a);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.write8(0xCC2C, g.a);
                g.tick(12); g.write8(0xD07D, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xD129, g.a);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5C23;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C1D;
                if g.should_yield() { return; }
                continue;
            }
            0x5C1D => {
                g.tick(12); g.write8(0xCC28, g.a);
                g.tick(12);
                g.pc = 0x5C23;
                if g.should_yield() { return; }
                continue;
            }
            0x5C22 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x5C23;
                if g.should_yield() { return; }
            }
            0x5C23 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EA4 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0x5EDA);
                g.pc = 0x5EAB;
                if g.should_yield() { return; }
            }
            0x5EAB => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EBD;
                    return;
                }
                g.tick(8);
                g.pc = 0x5EB0;
                if g.should_yield() { return; }
                continue;
            }
            0x5EB0 => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EB9;
                    return;
                }
                g.tick(8);
                g.pc = 0x5EB3;
                if g.should_yield() { return; }
                continue;
            }
            0x5EB3 => {
                g.tick(12); g.set_de(0x0008);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12);
                g.pc = 0x5EAB;
                if g.should_yield() { return; }
                continue;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3d_5eb9(g: &mut Gb) {
    loop {
        match g.pc {
            0x5EB9 => {
                g.tick(16); g.push16(0x5EBC); g.pc = 0x5EC1; return;
            }
            0x5EBC => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EBD => {
                g.tick(12); g.set_de(0x0000);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EC1 => {
                g.tick(16); g.push16(0x5EC4); g.pc = 0x3E6D; return;
            }
            0x5EC4 => {
                g.tick(8); g.alu_cp(0x66);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5ED6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EC8;
                if g.should_yield() { return; }
                continue;
            }
            0x5EC8 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.alu_cp(0xB2);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5ED6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5ECE;
                if g.should_yield() { return; }
                continue;
            }
            0x5ECE => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.alu_cp(0xE5);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5ED6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5ED4;
                if g.should_yield() { return; }
                continue;
            }
            0x5ED4 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x5ED6;
                if g.should_yield() { return; }
            }
            0x5ED6 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5FF2 => {
                g.tick(12); g.a = g.read8(0xD058);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6003;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FF8;
                if g.should_yield() { return; }
                continue;
            }
            0x5FF8 => {
                g.tick(12); g.a = g.read8(0xD058);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.write8(0xCFD7, g.a);
                g.tick(12);
                g.pc = 0x601D;
                if g.should_yield() { return; }
                continue;
            }
            0x6003 => {
                g.tick(12); g.a = g.read8(0xD731);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x600F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x600A;
                if g.should_yield() { return; }
                continue;
            }
            0x600A => {
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x600F;
                if g.should_yield() { return; }
                continue;
            }
            0x600F => {
                g.tick(12); g.a = g.read8(0xD13B);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6014;
                if g.should_yield() { return; }
                continue;
            }
            0x6014 => {
                g.tick(12); g.set_hl(0x783A);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x601C); g.pc = 0x3E84; return;
            }
            0x601C => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x601D;
                if g.should_yield() { return; }
                continue;
            }
            0x601D => {
                g.tick(12); g.a = g.read8(0xD35C);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_hl(0xD357);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x602B); g.pc = 0x6236; return;
            }
            0x602B => {
                g.tick(12); g.a = g.read8(0xCFD7);
                g.tick(8); g.alu_sub(0xC8);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x607C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6033;
                if g.should_yield() { return; }
                continue;
            }
            0x6033 => {
                g.tick(12); g.write8(0xD030, g.a);
                g.tick(16); g.push16(0x6039); g.pc = 0x3563; return;
            }
            0x6039 => {
                g.tick(12); g.set_hl(0x5BB6);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x6041); g.pc = 0x3E84; return;
            }
            0x6041 => {
                g.tick(12); g.set_hl(0x6DB8);
                g.tick(8); g.b = 0x0F;
                g.tick(16); g.push16(0x6049); g.pc = 0x3E84; return;
            }
            0x6049 => {
                g.tick(16); g.push16(0x604C); g.pc = 0x615A; return;
            }
            0x604C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFD7, g.a);
                g.tick(8); g.write8(0xFFE1, g.a);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCCDF, g.a);
                g.tick(12); g.set_hl(0xC3AC);
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x605E); g.pc = 0x3EB4; return;
            }
            0x605E => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFE7, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD056, g.a);
                g.tick(12); g.a = g.read8(0xD05B);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x60EB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x606F;
                if g.should_yield() { return; }
                continue;
            }
            0x606F => {
                g.tick(12); g.set_hl(0x430A);
                g.tick(8); g.b = 0x3D;
                g.tick(8); g.d = 0x04;
                g.tick(16); g.push16(0x6079); g.pc = 0x3E84; return;
            }
            0x6079 => {
                g.tick(16);
                g.pc = 0x60EB;
                if g.should_yield() { return; }
                continue;
            }
            0x607C => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD056, g.a);
                g.tick(12); g.set_hl(0x6C87);
                g.tick(8); g.b = 0x0F;
                g.tick(16); g.push16(0x6089); g.pc = 0x3E84; return;
            }
            0x6089 => {
                g.tick(12); g.set_hl(0x6DB8);
                g.tick(8); g.b = 0x0F;
                g.tick(16); g.push16(0x6091); g.pc = 0x3E84; return;
            }
            0x6091 => {
                g.tick(12); g.a = g.read8(0xD058);
                g.tick(8); g.alu_cp(0x91);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60A2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6098;
                if g.should_yield() { return; }
                continue;
            }
            0x6098 => {
                g.tick(12); g.set_hl(0x59AC);
                g.tick(8); g.b = 0x0F;
                g.tick(16); g.push16(0x60A0); g.pc = 0x3E84; return;
            }
            0x60A0 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60D7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60A2;
                if g.should_yield() { return; }
                continue;
            }
            0x60A2 => {
                g.tick(12); g.set_hl(0xD0C1);
                g.tick(8); g.a = 0x66;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.set_bc(0x6920);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCFD9);
                g.tick(8); g.a = 0x86;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x87;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x8E;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x92;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x93;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x50);
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0xB8;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.set_de(0x9000);
                g.tick(16); g.push16(0x60D1); g.pc = 0x143E; return;
            }
            0x60D1 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12);
                g.pc = 0x60DD;
                if g.should_yield() { return; }
                continue;
            }
            0x60D7 => {
                g.tick(12); g.set_de(0x9000);
                g.tick(16); g.push16(0x60DD); g.pc = 0x143E; return;
            }
            0x60DD => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD030, g.a);
                g.tick(8); g.write8(0xFFE1, g.a);
                g.tick(12); g.set_hl(0xC3AC);
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x60EB); g.pc = 0x3EB4; return;
            }
            0x60EB => {
                g.tick(8); g.b = 0x00;
                g.tick(16); g.push16(0x60F0); g.pc = 0x3E05; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3d_60f0(g: &mut Gb) {
    loop {
        match g.pc {
            0x60F0 => {
                g.tick(12); g.set_hl(0x404C);
                g.tick(8); g.b = 0x0F;
                g.tick(16); g.push16(0x60F8); g.pc = 0x3E84; return;
            }
            0x60F8 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0x6159);
                g.tick(16); g.push16(0x6101); g.pc = 0x3C36; return;
            }
            0x6101 => {
                g.tick(16); g.push16(0x6104); g.pc = 0x370F; return;
            }
            0x6104 => {
                g.tick(16); g.push16(0x6107); g.pc = 0x16DD; return;
            }
            0x6107 => {
                g.tick(8); g.a = 0x98;
                g.tick(8); g.write8(0xFFBD, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x6112); g.pc = 0x3DDB; return;
            }
            0x6112 => {
                g.tick(8); g.a = 0x9C;
                g.tick(8); g.write8(0xFFBD, g.a);
                g.tick(16); g.push16(0x6119); g.pc = 0x371B; return;
            }
            0x6119 => {
                g.tick(12); g.set_hl(0xC435);
                g.tick(12); g.set_bc(0x050A);
                g.tick(16); g.push16(0x6122); g.pc = 0x1692; return;
            }
            0x6122 => {
                g.tick(12); g.set_hl(0xC3A1);
                g.tick(12); g.set_bc(0x040A);
                g.tick(16); g.push16(0x612B); g.pc = 0x1692; return;
            }
            0x612B => {
                g.tick(16); g.push16(0x612E); g.pc = 0x0082; return;
            }
            0x612E => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0x4EB1);
                g.tick(8); g.b = 0x0F;
                if g.flag_z() {
                    g.tick(16); g.push16(0x613A); g.pc = 0x3E84; return;
                }
                g.tick(12);
                g.pc = 0x613A;
                if g.should_yield() { return; }
                continue;
            }
            0x613A => {
                g.tick(12); g.set_hl(0x4127);
                g.tick(8); g.b = 0x0F;
                g.tick(16); g.push16(0x6142); g.pc = 0x3E84; return;
            }
            0x6142 => {
                g.tick(12); g.set_hl(0x7765);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x614A); g.pc = 0x3E84; return;
            }
            0x614A => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD357, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD35C, g.a);
                g.tick(12); g.a = g.read8(0xD0D3);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x615A => {
                g.tick(12); g.a = g.read8(0xD032);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xD033);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = 0x13;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x616C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x616A;
                if g.should_yield() { return; }
                continue;
            }
            0x616A => {
                g.tick(8); g.a = 0x04;
                g.pc = 0x616C;
                if g.should_yield() { return; }
            }
            0x616C => {
                g.tick(16); g.push16(0x616F); g.pc = 0x36E3; return;
            }
            0x616F => {
                g.tick(12); g.set_de(0x9000);
                g.tick(8); g.a = 0x77;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16);
                g.pc = 0x144B;
                return;
            }
            0x6178 => {
                g.tick(12); g.a = g.read8(0xCFD8);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.set_hl(0xC405);
                g.tick(12); g.set_bc(0x0708);
                g.tick(16); g.push16(0x6187); g.pc = 0x1692; return;
            }
            0x6187 => {
                g.tick(12); g.set_hl(0x000D);
                g.tick(16); g.push16(0x618D); g.pc = 0x1407; return;
            }
            0x618D => {
                g.tick(8); g.a = 0x03;
                g.tick(16); g.push16(0x6192); g.pc = 0x3EB4; return;
            }
            0x6192 => {
                g.tick(12); g.set_de(0x9310);
                g.tick(16); g.push16(0x6198); g.pc = 0x14C7; return;
            }
            0x6198 => {
                g.tick(12); g.set_hl(0x8000);
                g.tick(12); g.set_de(0x9310);
                g.tick(8); g.c = 0x31;
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16);
                g.pc = 0x15FE;
                return;
            }
            0x61A6 => {
                g.tick(12); g.a = g.read8(0xCC4F);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.a = g.read8(0xCC50);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.a = g.read8(0xFFE1);
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(8); g.b = 0x4C;
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x61EF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x61BA;
                if g.should_yield() { return; }
                continue;
            }
            0x61BA => {
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x61BF); g.pc = 0x3DDB; return;
            }
            0x61BF => {
                g.tick(12); g.set_bc(0xFFD7);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD6C, g.a);
                g.tick(12); g.set_bc(0x0303);
                g.tick(8); g.a = 0x05;
                g.tick(16); g.push16(0x61D0); g.pc = 0x3EB4; return;
            }
            0x61D0 => {
                g.tick(8); g.c = 0x04;
                g.tick(16); g.push16(0x61D5); g.pc = 0x372F; return;
            }
            0x61D5 => {
                g.tick(12); g.set_bc(0xFFD7);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6C, g.a);
                g.tick(12); g.set_bc(0x0505);
                g.tick(8); g.a = 0x05;
                g.tick(16); g.push16(0x61E5); g.pc = 0x3EB4; return;
            }
            0x61E5 => {
                g.tick(8); g.c = 0x05;
                g.tick(16); g.push16(0x61EA); g.pc = 0x372F; return;
            }
            0x61EA => {
                g.tick(12); g.set_bc(0xFFD7);
                g.tick(12);
                g.pc = 0x61F2;
                if g.should_yield() { return; }
                continue;
            }
            0x61EF => {
                g.tick(12); g.set_bc(0xFF85);
                g.pc = 0x61F2;
                if g.should_yield() { return; }
            }
            0x61F2 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(8); g.alu_add(0x31);
                g.tick(12);
                g.pc = 0x6203;
                if g.should_yield() { return; }
                continue;
            }
            0x61F9 => {
                g.tick(12); g.a = g.read8(0xCC4F);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.a = g.read8(0xCC50);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.a = g.read8(0xFFE1);
                g.pc = 0x6203;
                if g.should_yield() { return; }
            }
            0x6203 => {
                g.tick(12); g.set_bc(0x0707);
                g.tick(12); g.set_de(0x0014);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD0A9);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6220;
                    return;
                }
                g.tick(8);
                g.pc = 0x6210;
                if g.should_yield() { return; }
                continue;
            }
            0x6210 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x6211;
                if g.should_yield() { return; }
            }
            0x6211 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.pc = 0x6213;
                if g.should_yield() { return; }
            }
            0x6213 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6213;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6219;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3d_6219(g: &mut Gb) {
    loop {
        match g.pc {
            0x6219 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6211;
                    return;
                }
                g.tick(8);
                g.pc = 0x621F;
                if g.should_yield() { return; }
                continue;
            }
            0x621F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6220 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x6227;
                if g.should_yield() { return; }
            }
            0x6227 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.pc = 0x6229;
                if g.should_yield() { return; }
            }
            0x6229 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6229;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x622F;
                if g.should_yield() { return; }
                continue;
            }
            0x622F => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6227;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6235;
                if g.should_yield() { return; }
                continue;
            }
            0x6235 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6236 => {
                g.tick(8); g.a = g.read8(0xFFD7);
                g.tick(12); g.write8(0xD0D3, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(12); g.write8(0xCF0B, g.a);
                g.tick(12); g.set_hl(0xCC2B);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xCC36, g.a);
                g.tick(12); g.write8(0xD05D, g.a);
                g.tick(12); g.write8(0xD013, g.a);
                g.tick(12); g.write8(0xD057, g.a);
                g.tick(12); g.write8(0xCC2F, g.a);
                g.tick(12); g.write8(0xD077, g.a);
                g.tick(12); g.write8(0xD35C, g.a);
                g.tick(12); g.set_hl(0xCF1C);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(8); g.b = 0x3C;
                g.pc = 0x6268;
                if g.should_yield() { return; }
            }
            0x6268 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6268;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x626C;
                if g.should_yield() { return; }
                continue;
            }
            0x626C => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCCD9, g.a);
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0xD9);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6280;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6277;
                if g.should_yield() { return; }
                continue;
            }
            0x6277 => {
                g.tick(8); g.alu_cp(0xDD);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6280;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x627B;
                if g.should_yield() { return; }
                continue;
            }
            0x627B => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD059, g.a);
                g.pc = 0x6280;
                if g.should_yield() { return; }
            }
            0x6280 => {
                g.tick(12); g.set_hl(0x5064);
                g.tick(8); g.b = 0x02;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x6288 => {
                g.tick(12); g.set_hl(0xD062);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6293;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6290;
                if g.should_yield() { return; }
                continue;
            }
            0x6290 => {
                g.tick(12); g.set_hl(0xD067);
                g.pc = 0x6293;
                if g.should_yield() { return; }
            }
            0x6293 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x62A7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6297;
                if g.should_yield() { return; }
                continue;
            }
            0x6297 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x7B83);
                g.tick(8); g.b = 0x0F;
                g.tick(16); g.push16(0x62A1); g.pc = 0x3E84; return;
            }
            0x62A1 => {
                g.tick(12); g.set_hl(0x62B4);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x62A7 => {
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x62AC); g.pc = 0x372F; return;
            }
            0x62AC => {
                g.tick(12); g.set_hl(0x7B2E);
                g.tick(8); g.b = 0x0F;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x62BA => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_de(0xD014);
                g.tick(12); g.set_hl(0xD022);
                g.tick(12); g.a = g.read8(0xCFD1);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x62D1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x62C8;
                if g.should_yield() { return; }
                continue;
            }
            0x62C8 => {
                g.tick(12); g.set_de(0xCFE5);
                g.tick(12); g.set_hl(0xCFF3);
                g.tick(12); g.a = g.read8(0xCFCB);
                g.pc = 0x62D1;
                if g.should_yield() { return; }
            }
            0x62D1 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sbc(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6365;
                    return;
                }
                g.tick(12);
                g.pc = 0x62DB;
                if g.should_yield() { return; }
                continue;
            }
            0x62DB => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_cp(0x9C);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6305;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x62E0;
                if g.should_yield() { return; }
                continue;
            }
            0x62E0 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.af());
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x62E8); g.pc = 0x372F; return;
            }
            0x62E8 => {
                g.tick(12); g.set_hl(0xD017);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x62F3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x62F0;
                if g.should_yield() { return; }
                continue;
            }
            0x62F0 => {
                g.tick(12); g.set_hl(0xCFE8);
                g.pc = 0x62F3;
                if g.should_yield() { return; }
            }
            0x62F3 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.write8(g.hl(), 0x02);
                g.tick(12); g.set_hl(0x6370);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x62FF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x62FC;
                if g.should_yield() { return; }
                continue;
            }
            0x62FC => {
                g.tick(12); g.set_hl(0x6375);
                g.pc = 0x62FF;
                if g.should_yield() { return; }
            }
            0x62FF => {
                g.tick(16); g.push16(0x6302); g.pc = 0x3C36; return;
            }
            0x6302 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x6305;
                if g.should_yield() { return; }
            }
            0x6305 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(12); g.write8(0xCEE9, g.a);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEEA, g.a);
                g.tick(4); let v_t = g.a; g.b = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6315;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6311;
                if g.should_yield() { return; }
                continue;
            }
            0x6311 => {
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.c); g.c = v_r;
                g.pc = 0x6315;
                if g.should_yield() { return; }
            }
            0x6315 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(12); g.write8(0xCEEB, g.a);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.write8(0xCEED, g.a);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(12); g.write8(0xCEEC, g.a);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.write8(0xCEEE, g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sbc(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x633D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6332;
                if g.should_yield() { return; }
                continue;
            }
            0x6332 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.write8(0xCEEE, g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.write8(0xCEED, g.a);
                g.pc = 0x633D;
                if g.should_yield() { return; }
            }
            0x633D => {
                g.tick(12); g.set_hl(0x7B83);
                g.tick(16); g.push16(0x6343); g.pc = 0x64A7; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3d_6343(g: &mut Gb) {
    loop {
        match g.pc {
            0x6343 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0xC45E);
                g.tick(8); g.a = 0x01;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6351;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x634D;
                if g.should_yield() { return; }
                continue;
            }
            0x634D => {
                g.tick(12); g.set_hl(0xC3CA);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x6351;
                if g.should_yield() { return; }
            }
            0x6351 => {
                g.tick(12); g.write8(0xCF93, g.a);
                g.tick(8); g.a = 0x48;
                g.tick(16); g.push16(0x6359); g.pc = 0x3EB4; return;
            }
            0x6359 => {
                g.tick(12); g.set_hl(0x4E1F);
                g.tick(16); g.push16(0x635F); g.pc = 0x64A7; return;
            }
            0x635F => {
                g.tick(12); g.set_hl(0x637A);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x6365 => {
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x636A); g.pc = 0x372F; return;
            }
            0x636A => {
                g.tick(12); g.set_hl(0x7B2E);
                g.tick(16);
                g.pc = 0x64A7;
                return;
            }
            0x637F => {
                g.tick(12); g.set_hl(0xD013);
                g.tick(12); g.set_de(0xCFE4);
                g.tick(12); g.set_bc(0xD068);
                g.tick(12); g.a = g.read8(0xD066);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x639F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6390;
                if g.should_yield() { return; }
                continue;
            }
            0x6390 => {
                g.tick(12); g.set_hl(0xCFE4);
                g.tick(12); g.set_de(0xD013);
                g.tick(12); g.set_bc(0xD063);
                g.tick(12); g.write8(0xCC2E, g.a);
                g.tick(12); g.a = g.read8(0xD061);
                g.pc = 0x639F;
                if g.should_yield() { return; }
            }
            0x639F => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6452;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x63A4;
                if g.should_yield() { return; }
                continue;
            }
            0x63A4 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xD062);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x63B2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x63AF;
                if g.should_yield() { return; }
                continue;
            }
            0x63AF => {
                g.tick(12); g.set_hl(0xD067);
                g.pc = 0x63B2;
                if g.should_yield() { return; }
            }
            0x63B2 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(4, v_t);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_hl(0x5816);
                g.tick(8); g.b = 0x1E;
                if !g.flag_z() {
                    g.tick(16); g.push16(0x63BD); g.pc = 0x3E84; return;
                }
                g.tick(12);
                g.pc = 0x63BD;
                if g.should_yield() { return; }
                continue;
            }
            0x63BD => {
                g.tick(12); g.a = g.read8(0xD354);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(12); g.set_hl(0x7B83);
                g.tick(8); g.b = 0x0F;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x63CD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x63C8;
                if g.should_yield() { return; }
                continue;
            }
            0x63C8 => {
                g.tick(12); g.set_hl(0x58C8);
                g.tick(8); g.b = 0x1E;
                g.pc = 0x63CD;
                if g.should_yield() { return; }
            }
            0x63CD => {
                g.tick(16); g.push16(0x63D0); g.pc = 0x3E84; return;
            }
            0x63D0 => {
                g.tick(12); g.set_hl(0x58B2);
                g.tick(8); g.b = 0x1E;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x63D9); g.pc = 0x3E84; return;
                }
                g.tick(12);
                g.pc = 0x63D9;
                if g.should_yield() { return; }
                continue;
            }
            0x63D9 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(8);
                g.a = g.a | 0x08;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.set_bc(0x0005);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(16); g.push16(0x63F1); g.pc = 0x00B1; return;
            }
            0x63F1 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6400;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x63F6;
                if g.should_yield() { return; }
                continue;
            }
            0x63F6 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(12); g.write8(0xCCEB, g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(12); g.write8(0xCCEC, g.a);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.pc = 0x6400;
                if g.should_yield() { return; }
            }
            0x6400 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.set_bc(0x0008);
                g.tick(16); g.push16(0x6412); g.pc = 0x00B1; return;
            }
            0x6412 => {
                g.tick(12); g.set_bc(0xFFEF);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.b = 0x04;
                g.pc = 0x6418;
                if g.should_yield() { return; }
            }
            0x6418 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x641E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x641C;
                if g.should_yield() { return; }
                continue;
            }
            0x641C => {
                g.tick(8); g.a = 0x05;
                g.pc = 0x641E;
                if g.should_yield() { return; }
            }
            0x641E => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6418;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6423;
                if g.should_yield() { return; }
                continue;
            }
            0x6423 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x642B); g.pc = 0x2E93; return;
            }
            0x642B => {
                g.tick(12); g.set_hl(0xCD26);
                g.tick(12); g.set_de(0xCD12);
                g.tick(16); g.push16(0x6434); g.pc = 0x6443; return;
            }
            0x6434 => {
                g.tick(12); g.set_hl(0xCD2E);
                g.tick(12); g.set_de(0xCD1A);
                g.tick(16); g.push16(0x643D); g.pc = 0x6443; return;
            }
            0x643D => {
                g.tick(12); g.set_hl(0x6458);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x6443 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x644C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6448;
                if g.should_yield() { return; }
                continue;
            }
            0x6448 => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.pc = 0x644C;
                if g.should_yield() { return; }
            }
            0x644C => {
                g.tick(12); g.set_bc(0x0008);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x6452 => {
                g.tick(12); g.set_hl(0x7B2E);
                g.tick(16);
                g.pc = 0x64A7;
                return;
            }
            0x645D => {
                g.tick(12); g.set_hl(0xD063);
                g.tick(12); g.set_de(0xCFD2);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x646E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6468;
                if g.should_yield() { return; }
                continue;
            }
            0x6468 => {
                g.tick(12); g.set_hl(0xD068);
                g.tick(12); g.set_de(0xCFCC);
                g.pc = 0x646E;
                if g.should_yield() { return; }
            }
            0x646E => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x40);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x647E;
                    return;
                }
                g.tick(8);
                g.pc = 0x6473;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

