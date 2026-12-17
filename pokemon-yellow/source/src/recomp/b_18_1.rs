// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x18 (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_18_5a2c(g: &mut Gb) {
    loop {
        match g.pc {
            0x5A2C => {
                g.tick(8); g.a = 0x65;
                g.tick(16); g.push16(0x5A31); g.pc = 0x118B; return;
            }
            0x5A31 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5B74 => {
                g.tick(16); g.push16(0x5B77); g.pc = 0x3C2C; return;
            }
            0x5B77 => {
                g.tick(12); g.set_hl(0x5BA7);
                g.tick(12); g.set_de(0x5B87);
                g.tick(12); g.a = g.read8(0xD608);
                g.tick(16); g.push16(0x5B83); g.pc = 0x30FC; return;
            }
            0x5B83 => {
                g.tick(12); g.write8(0xD608, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5BD9 => {
                g.tick(12); g.set_hl(0x5BA7);
                g.tick(16); g.push16(0x5BDF); g.pc = 0x3168; return;
            }
            0x5BDF => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5BE3 => {
                g.tick(12); g.set_hl(0x5BB3);
                g.tick(16); g.push16(0x5BE9); g.pc = 0x3168; return;
            }
            0x5BE9 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5BED => {
                g.tick(12); g.set_hl(0x5BBF);
                g.tick(16); g.push16(0x5BF3); g.pc = 0x3168; return;
            }
            0x5BF3 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5BF7 => {
                g.tick(12); g.set_hl(0x5BCB);
                g.tick(16); g.push16(0x5BFD); g.pc = 0x3168; return;
            }
            0x5BFD => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5C01 => {
                g.tick(16); g.push16(0x5C04); g.pc = 0x370F; return;
            }
            0x5C04 => {
                g.tick(12); g.set_hl(0x5C15);
                g.tick(16); g.push16(0x5C0A); g.pc = 0x3C36; return;
            }
            0x5C0A => {
                g.tick(16); g.push16(0x5C0D); g.pc = 0x371B; return;
            }
            0x5C0D => {
                g.tick(8); g.a = 0x84;
                g.tick(16); g.push16(0x5C12); g.pc = 0x347D; return;
            }
            0x5C12 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5D6C => {
                g.tick(16); g.push16(0x5D6F); g.pc = 0x3C29; return;
            }
            0x5D6F => {
                g.tick(12); g.set_hl(0x5D9B);
                g.tick(12); g.set_de(0x5D7F);
                g.tick(12); g.a = g.read8(0xD628);
                g.tick(16); g.push16(0x5D7B); g.pc = 0x30FC; return;
            }
            0x5D7B => {
                g.tick(12); g.write8(0xD628, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5DE5 => {
                g.tick(12); g.set_hl(0x5D9B);
                g.tick(16); g.push16(0x5DEB); g.pc = 0x3168; return;
            }
            0x5DEB => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5DEF => {
                g.tick(12); g.set_hl(0x5DA7);
                g.tick(16); g.push16(0x5DF5); g.pc = 0x3168; return;
            }
            0x5DF5 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5DF9 => {
                g.tick(12); g.set_hl(0x5DB3);
                g.tick(16); g.push16(0x5DFF); g.pc = 0x3168; return;
            }
            0x5DFF => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5E03 => {
                g.tick(12); g.set_hl(0x5DBF);
                g.tick(16); g.push16(0x5E09); g.pc = 0x3168; return;
            }
            0x5E09 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5E0D => {
                g.tick(12); g.set_hl(0x5DCB);
                g.tick(16); g.push16(0x5E13); g.pc = 0x3168; return;
            }
            0x5E13 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5E17 => {
                g.tick(12); g.set_hl(0x5DD7);
                g.tick(16); g.push16(0x5E1D); g.pc = 0x3168; return;
            }
            0x5E1D => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5E25 => {
                g.tick(8); g.a = 0x29;
                g.tick(16); g.push16(0x5E2A); g.pc = 0x118B; return;
            }
            0x5E2A => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5F3D => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_18_5f61(g: &mut Gb) {
    loop {
        match g.pc {
            0x5F61 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x5F85 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x6111 => {
                g.tick(16); g.push16(0x6114); g.pc = 0x6127; return;
            }
            0x6114 => {
                g.tick(16); g.push16(0x6117); g.pc = 0x3C29; return;
            }
            0x6117 => {
                g.tick(12); g.set_hl(0x648A);
                g.tick(12); g.set_de(0x6190);
                g.tick(12); g.a = g.read8(0xD658);
                g.tick(16); g.push16(0x6123); g.pc = 0x30FC; return;
            }
            0x6123 => {
                g.tick(12); g.write8(0xD658, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6127 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x612F;
                if g.should_yield() { return; }
                continue;
            }
            0x612F => {
                g.tick(12); g.set_hl(0x614C);
                g.tick(16); g.push16(0x6135); g.pc = 0x614F; return;
            }
            0x6135 => {
                g.tick(16); g.push16(0x6138); g.pc = 0x617B; return;
            }
            0x6138 => {
                g.tick(12); g.a = g.read8(0xD837);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x613E;
                if g.should_yield() { return; }
                continue;
            }
            0x613E => {
                g.tick(8); g.a = 0x20;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0603);
                g.tick(8); g.a = 0x17;
                g.tick(16); g.push16(0x614B); g.pc = 0x3EB4; return;
            }
            0x614B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x614F => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD73E);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFE0, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x615B;
                if g.should_yield() { return; }
            }
            0x615B => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6177;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6160;
                if g.should_yield() { return; }
                continue;
            }
            0x6160 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xFFE0);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x616C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6169;
                if g.should_yield() { return; }
                continue;
            }
            0x6169 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x615B;
                if g.should_yield() { return; }
                continue;
            }
            0x616C => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x615B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6170;
                if g.should_yield() { return; }
                continue;
            }
            0x6170 => {
                g.tick(12); g.set_hl(0xD73E);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6177 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFE0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x617B => {
                g.tick(8); g.a = g.read8(0xFFE0);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x617F;
                if g.should_yield() { return; }
                continue;
            }
            0x617F => {
                g.tick(12); g.set_hl(0xD837);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x649C => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x64A1); g.pc = 0x372F; return;
            }
            0x64A1 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xCD4F, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xCD50, g.a);
                g.tick(8); g.a = 0x4C;
                g.tick(16); g.push16(0x64B5); g.pc = 0x3EB4; return;
            }
            0x64B5 => {
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x64BA); g.pc = 0x372F; return;
            }
            0x64BA => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x64CC => {
                g.tick(8); g.c = 0x40;
                g.tick(16); g.push16(0x64D1); g.pc = 0x372F; return;
            }
            0x64D1 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x64D5 => {
                g.tick(12); g.a = g.read8(0xD837);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6500;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x64DD;
                if g.should_yield() { return; }
                continue;
            }
            0x64DD => {
                g.tick(12); g.set_hl(0x6509);
                g.tick(16); g.push16(0x64E3); g.pc = 0x3C36; return;
            }
            0x64E3 => {
                g.tick(12); g.set_bc(0x0101);
                g.tick(16); g.push16(0x64E9); g.pc = 0x3E3F; return;
            }
            0x64E9 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x64F8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x64EB;
                if g.should_yield() { return; }
                continue;
            }
            0x64EB => {
                g.tick(12); g.set_hl(0x650E);
                g.tick(16); g.push16(0x64F1); g.pc = 0x3C36; return;
            }
            0x64F1 => {
                g.tick(12); g.set_hl(0xD837);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x6506;
                return;
            }
            0x64F8 => {
                g.tick(12); g.set_hl(0x6519);
                g.tick(16); g.push16(0x64FE); g.pc = 0x3C36; return;
            }
            0x64FE => {
                g.tick(12);
                g.pc = 0x6506;
                return;
            }
            0x6500 => {
                g.tick(12); g.set_hl(0x6514);
                g.tick(16); g.push16(0x6506); g.pc = 0x3C36; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_18_6506(g: &mut Gb) {
    loop {
        match g.pc {
            0x6506 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6533 => {
                g.tick(12); g.set_hl(0x648A);
                g.tick(16); g.push16(0x6539); g.pc = 0x3168; return;
            }
            0x6539 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x65E8 => {
                g.tick(16); g.push16(0x65EB); g.pc = 0x3C29; return;
            }
            0x65EB => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x65F1;
                if g.should_yield() { return; }
                continue;
            }
            0x65F1 => {
                g.tick(12); g.set_hl(0x6611);
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x65F8;
                if g.should_yield() { return; }
            }
            0x65F8 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x65FC;
                if g.should_yield() { return; }
                continue;
            }
            0x65FC => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6602;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65FF;
                if g.should_yield() { return; }
                continue;
            }
            0x65FF => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x65F8;
                if g.should_yield() { return; }
                continue;
            }
            0x6602 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(12); g.a = g.read8(0xD729);
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                g.tick(8); g.a = 0x0F;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x660E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x660C;
                if g.should_yield() { return; }
                continue;
            }
            0x660C => {
                g.tick(8); g.a = 0x0E;
                g.pc = 0x660E;
                if g.should_yield() { return; }
            }
            0x660E => {
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x662C => {
                g.tick(16); g.push16(0x662F); g.pc = 0x3C29; return;
            }
            0x662F => {
                g.tick(12); g.set_hl(0x664D);
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x6636;
                if g.should_yield() { return; }
            }
            0x6636 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x663A;
                if g.should_yield() { return; }
                continue;
            }
            0x663A => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6641;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x663D;
                if g.should_yield() { return; }
                continue;
            }
            0x663D => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x6636;
                if g.should_yield() { return; }
                continue;
            }
            0x6641 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6636;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6649;
                if g.should_yield() { return; }
                continue;
            }
            0x6649 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x66E1 => {
                g.tick(16); g.push16(0x66E4); g.pc = 0x3C29; return;
            }
            0x66E4 => {
                g.tick(8); g.a = 0x10;
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x66EE => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x66F4;
                if g.should_yield() { return; }
                continue;
            }
            0x66F4 => {
                g.tick(16); g.push16(0x66F7); g.pc = 0x3C29; return;
            }
            0x66F7 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF0C, g.a);
                g.tick(8); g.a = 0x21;
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

