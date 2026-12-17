// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x14 (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_14_5c0a(g: &mut Gb) {
    loop {
        match g.pc {
            0x5C0A => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD73E);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFE0, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x5C16;
                if g.should_yield() { return; }
            }
            0x5C16 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C32;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C1B;
                if g.should_yield() { return; }
                continue;
            }
            0x5C1B => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xFFE0);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C27;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C24;
                if g.should_yield() { return; }
                continue;
            }
            0x5C24 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x5C16;
                if g.should_yield() { return; }
                continue;
            }
            0x5C27 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C16;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C2B;
                if g.should_yield() { return; }
                continue;
            }
            0x5C2B => {
                g.tick(12); g.set_hl(0xD73E);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5C32 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFE0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5C36 => {
                g.tick(12); g.set_hl(0xD82F);
                g.tick(8); g.a = g.read8(0xFFE0);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5C3D;
                if g.should_yield() { return; }
                continue;
            }
            0x5C3D => {
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C44;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C41;
                if g.should_yield() { return; }
                continue;
            }
            0x5C41 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x10; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5C44 => {
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C4B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C48;
                if g.should_yield() { return; }
                continue;
            }
            0x5C48 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5C4B => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5DB8 => {
                g.tick(12); g.a = g.read8(0xD72D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5DCE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5DBF;
                if g.should_yield() { return; }
                continue;
            }
            0x5DBF => {
                g.tick(12); g.a = g.read8(0xD837);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5DF3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5DC6;
                if g.should_yield() { return; }
                continue;
            }
            0x5DC6 => {
                g.tick(12); g.set_hl(0x5E06);
                g.tick(16); g.push16(0x5DCC); g.pc = 0x3C36; return;
            }
            0x5DCC => {
                g.tick(12);
                g.pc = 0x5DF9;
                if g.should_yield() { return; }
                continue;
            }
            0x5DCE => {
                g.tick(12); g.set_hl(0x5DFC);
                g.tick(16); g.push16(0x5DD4); g.pc = 0x3C36; return;
            }
            0x5DD4 => {
                g.tick(12); g.set_bc(0x130F);
                g.tick(16); g.push16(0x5DDA); g.pc = 0x3E59; return;
            }
            0x5DDA => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5DF9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5DDC;
                if g.should_yield() { return; }
                continue;
            }
            0x5DDC => {
                g.tick(12); g.a = g.read8(0xCCD3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x5DE3); g.pc = 0x3852; return;
                }
                g.tick(12);
                g.pc = 0x5DE3;
                if g.should_yield() { return; }
                continue;
            }
            0x5DE3 => {
                g.tick(16); g.push16(0x5DE6); g.pc = 0x3C29; return;
            }
            0x5DE6 => {
                g.tick(12); g.set_hl(0x5E01);
                g.tick(16); g.push16(0x5DEC); g.pc = 0x3C36; return;
            }
            0x5DEC => {
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x5DF9;
                if g.should_yield() { return; }
                continue;
            }
            0x5DF3 => {
                g.tick(12); g.set_hl(0x5E0B);
                g.tick(16); g.push16(0x5DF9); g.pc = 0x3C36; return;
            }
            0x5DF9 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5E11 => {
                g.tick(12); g.a = g.read8(0xD837);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E20;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E18;
                if g.should_yield() { return; }
                continue;
            }
            0x5E18 => {
                g.tick(12); g.set_hl(0x5E29);
                g.tick(16); g.push16(0x5E1E); g.pc = 0x3C36; return;
            }
            0x5E1E => {
                g.tick(12);
                g.pc = 0x5E26;
                if g.should_yield() { return; }
                continue;
            }
            0x5E20 => {
                g.tick(12); g.set_hl(0x5E2E);
                g.tick(16); g.push16(0x5E26); g.pc = 0x3C36; return;
            }
            0x5E26 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5E34 => {
                g.tick(12); g.a = g.read8(0xD837);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E43;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E3B;
                if g.should_yield() { return; }
                continue;
            }
            0x5E3B => {
                g.tick(12); g.set_hl(0x5E4C);
                g.tick(16); g.push16(0x5E41); g.pc = 0x3C36; return;
            }
            0x5E41 => {
                g.tick(12);
                g.pc = 0x5E49;
                if g.should_yield() { return; }
                continue;
            }
            0x5E43 => {
                g.tick(12); g.set_hl(0x5E51);
                g.tick(16); g.push16(0x5E49); g.pc = 0x3C36; return;
            }
            0x5E49 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_14_5e57(g: &mut Gb) {
    loop {
        match g.pc {
            0x5E57 => {
                g.tick(12); g.a = g.read8(0xD837);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E66;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E5E;
                if g.should_yield() { return; }
                continue;
            }
            0x5E5E => {
                g.tick(12); g.set_hl(0x5E6F);
                g.tick(16); g.push16(0x5E64); g.pc = 0x3C36; return;
            }
            0x5E64 => {
                g.tick(12);
                g.pc = 0x5E6C;
                if g.should_yield() { return; }
                continue;
            }
            0x5E66 => {
                g.tick(12); g.set_hl(0x5E74);
                g.tick(16); g.push16(0x5E6C); g.pc = 0x3C36; return;
            }
            0x5E6C => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5E7A => {
                g.tick(12); g.set_hl(0x5D86);
                g.tick(16); g.push16(0x5E80); g.pc = 0x3168; return;
            }
            0x5E80 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5E93 => {
                g.tick(12); g.set_hl(0x5D92);
                g.tick(16); g.push16(0x5E99); g.pc = 0x3168; return;
            }
            0x5E99 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5EAC => {
                g.tick(12); g.set_hl(0x5D9E);
                g.tick(16); g.push16(0x5EB2); g.pc = 0x3168; return;
            }
            0x5EB2 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5EC5 => {
                g.tick(12); g.set_hl(0x5DAA);
                g.tick(16); g.push16(0x5ECB); g.pc = 0x3168; return;
            }
            0x5ECB => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5EDE => {
                g.tick(12); g.set_hl(0x5EE7);
                g.tick(16); g.push16(0x5EE4); g.pc = 0x3C36; return;
            }
            0x5EE4 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6001 => {
                g.tick(16); g.push16(0x6004); g.pc = 0x6017; return;
            }
            0x6004 => {
                g.tick(16); g.push16(0x6007); g.pc = 0x3C29; return;
            }
            0x6007 => {
                g.tick(12); g.set_hl(0x6080);
                g.tick(12); g.set_de(0x6070);
                g.tick(12); g.a = g.read8(0xD63B);
                g.tick(16); g.push16(0x6013); g.pc = 0x30FC; return;
            }
            0x6013 => {
                g.tick(12); g.write8(0xD63B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6017 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x601F;
                if g.should_yield() { return; }
                continue;
            }
            0x601F => {
                g.tick(12); g.a = g.read8(0xD795);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x603F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6026;
                if g.should_yield() { return; }
                continue;
            }
            0x6026 => {
                g.tick(8); g.a = 0x0E;
                g.tick(12); g.set_bc(0x0204);
                g.tick(16); g.push16(0x602E); g.pc = 0x6058; return;
            }
            0x602E => {
                g.tick(8); g.a = 0x54;
                g.tick(12); g.set_bc(0x0409);
                g.tick(16); g.push16(0x6036); g.pc = 0x6058; return;
            }
            0x6036 => {
                g.tick(8); g.a = 0x5F;
                g.tick(12); g.set_bc(0x0B03);
                g.tick(16); g.push16(0x603E); g.pc = 0x6058; return;
            }
            0x603E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x603F => {
                g.tick(8); g.a = 0x5F;
                g.tick(12); g.set_bc(0x0204);
                g.tick(16); g.push16(0x6047); g.pc = 0x6058; return;
            }
            0x6047 => {
                g.tick(8); g.a = 0x0E;
                g.tick(12); g.set_bc(0x0409);
                g.tick(16); g.push16(0x604F); g.pc = 0x6058; return;
            }
            0x604F => {
                g.tick(8); g.a = 0x0E;
                g.tick(12); g.set_bc(0x0B03);
                g.tick(16); g.push16(0x6057); g.pc = 0x6058; return;
            }
            0x6057 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6058 => {
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(8); g.a = 0x17;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x6060 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6066;
                if g.should_yield() { return; }
                continue;
            }
            0x6066 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16);
                g.pc = 0x2817;
                return;
            }
            0x608E => {
                g.tick(12); g.set_hl(0x6080);
                g.tick(16); g.push16(0x6094); g.pc = 0x3168; return;
            }
            0x6094 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6217 => {
                g.tick(16); g.push16(0x621A); g.pc = 0x622D; return;
            }
            0x621A => {
                g.tick(16); g.push16(0x621D); g.pc = 0x3C29; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_14_621d(g: &mut Gb) {
    loop {
        match g.pc {
            0x621D => {
                g.tick(12); g.set_hl(0x62BF);
                g.tick(12); g.set_de(0x625E);
                g.tick(12); g.a = g.read8(0xD63C);
                g.tick(16); g.push16(0x6229); g.pc = 0x30FC; return;
            }
            0x6229 => {
                g.tick(12); g.write8(0xD63C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x622D => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6235;
                if g.should_yield() { return; }
                continue;
            }
            0x6235 => {
                g.tick(12); g.a = g.read8(0xD795);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x624D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x623C;
                if g.should_yield() { return; }
                continue;
            }
            0x623C => {
                g.tick(8); g.a = 0x0E;
                g.tick(12); g.set_bc(0x0207);
                g.tick(16); g.push16(0x6244); g.pc = 0x6058; return;
            }
            0x6244 => {
                g.tick(8); g.a = 0x5F;
                g.tick(12); g.set_bc(0x0507);
                g.tick(16); g.push16(0x624C); g.pc = 0x6058; return;
            }
            0x624C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x624D => {
                g.tick(8); g.a = 0x5F;
                g.tick(12); g.set_bc(0x0207);
                g.tick(16); g.push16(0x6255); g.pc = 0x6058; return;
            }
            0x6255 => {
                g.tick(8); g.a = 0x0E;
                g.tick(12); g.set_bc(0x0507);
                g.tick(16); g.push16(0x625D); g.pc = 0x6058; return;
            }
            0x625D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x62A3 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x62A9;
                if g.should_yield() { return; }
                continue;
            }
            0x62A9 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0x06;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16);
                g.pc = 0x2817;
                return;
            }
            0x62D9 => {
                g.tick(12); g.set_hl(0x62BF);
                g.tick(16); g.push16(0x62DF); g.pc = 0x3168; return;
            }
            0x62DF => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x62E3 => {
                g.tick(12); g.set_hl(0x62CB);
                g.tick(16); g.push16(0x62E9); g.pc = 0x3168; return;
            }
            0x62E9 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x63E2 => {
                g.tick(16); g.push16(0x63E5); g.pc = 0x63F8; return;
            }
            0x63E5 => {
                g.tick(16); g.push16(0x63E8); g.pc = 0x3C29; return;
            }
            0x63E8 => {
                g.tick(12); g.set_hl(0x6471);
                g.tick(12); g.set_de(0x6459);
                g.tick(12); g.a = g.read8(0xD63D);
                g.tick(16); g.push16(0x63F4); g.pc = 0x30FC; return;
            }
            0x63F4 => {
                g.tick(12); g.write8(0xD63D, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x63F8 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6400;
                if g.should_yield() { return; }
                continue;
            }
            0x6400 => {
                g.tick(12); g.a = g.read8(0xD795);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6428;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6407;
                if g.should_yield() { return; }
                continue;
            }
            0x6407 => {
                g.tick(8); g.a = 0x0E;
                g.tick(12); g.set_bc(0x080D);
                g.tick(16); g.push16(0x640F); g.pc = 0x6058; return;
            }
            0x640F => {
                g.tick(8); g.a = 0x0E;
                g.tick(12); g.set_bc(0x0B06);
                g.tick(16); g.push16(0x6417); g.pc = 0x6058; return;
            }
            0x6417 => {
                g.tick(8); g.a = 0x5F;
                g.tick(12); g.set_bc(0x0304);
                g.tick(16); g.push16(0x641F); g.pc = 0x6058; return;
            }
            0x641F => {
                g.tick(8); g.a = 0x54;
                g.tick(12); g.set_bc(0x0808);
                g.tick(16); g.push16(0x6427); g.pc = 0x6058; return;
            }
            0x6427 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6428 => {
                g.tick(8); g.a = 0x2D;
                g.tick(12); g.set_bc(0x080D);
                g.tick(16); g.push16(0x6430); g.pc = 0x6058; return;
            }
            0x6430 => {
                g.tick(8); g.a = 0x5F;
                g.tick(12); g.set_bc(0x0B06);
                g.tick(16); g.push16(0x6438); g.pc = 0x6058; return;
            }
            0x6438 => {
                g.tick(8); g.a = 0x0E;
                g.tick(12); g.set_bc(0x0304);
                g.tick(16); g.push16(0x6440); g.pc = 0x6058; return;
            }
            0x6440 => {
                g.tick(8); g.a = 0x0E;
                g.tick(12); g.set_bc(0x0808);
                g.tick(16); g.push16(0x6448); g.pc = 0x6058; return;
            }
            0x6448 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6449 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x644F;
                if g.should_yield() { return; }
                continue;
            }
            0x644F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0x09;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16);
                g.pc = 0x2817;
                return;
            }
            0x648B => {
                g.tick(12); g.set_hl(0x6471);
                g.tick(16); g.push16(0x6491); g.pc = 0x3168; return;
            }
            0x6491 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_14_6495(g: &mut Gb) {
    loop {
        match g.pc {
            0x6495 => {
                g.tick(12); g.set_hl(0x647D);
                g.tick(16); g.push16(0x649B); g.pc = 0x3168; return;
            }
            0x649B => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x65D8 => {
                g.tick(12); g.set_hl(0x6645);
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x65DF;
                if g.should_yield() { return; }
            }
            0x65DF => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x65E3;
                if g.should_yield() { return; }
                continue;
            }
            0x65E3 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65DF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65E6;
                if g.should_yield() { return; }
                continue;
            }
            0x65E6 => {
                g.tick(12); g.a = g.read8(0xCFC5);
                g.tick(8); g.alu_cp(0x18);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65FC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65ED;
                if g.should_yield() { return; }
                continue;
            }
            0x65ED => {
                g.tick(8); g.alu_cp(0x24);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65FC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65F1;
                if g.should_yield() { return; }
                continue;
            }
            0x65F1 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0xEB);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x65F8;
                if g.should_yield() { return; }
                continue;
            }
            0x65F8 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_cp(0x5E);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x65FC;
                if g.should_yield() { return; }
                continue;
            }
            0x65FC => {
                g.tick(8); g.b = 0x30;
                g.tick(16); g.push16(0x6601); g.pc = 0x3422; return;
            }
            0x6601 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x663E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6603;
                if g.should_yield() { return; }
                continue;
            }
            0x6603 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x660E); g.pc = 0x3F3A; return;
            }
            0x660E => {
                g.tick(16); g.push16(0x6611); g.pc = 0x665F; return;
            }
            0x6611 => {
                g.tick(8);
                let v_r = g.cb_srl(g.d); g.d = v_r;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.write8(0xD73E, g.a);
                g.tick(8);
                let v_r = g.cb_srl(g.e); g.e = v_r;
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.write8(0xD73F, g.a);
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0xEB);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x662A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6626;
                if g.should_yield() { return; }
                continue;
            }
            0x6626 => {
                g.tick(8); g.a = 0x03;
                g.tick(12);
                g.pc = 0x662C;
                if g.should_yield() { return; }
                continue;
            }
            0x662A => {
                g.tick(8); g.a = 0x0E;
                g.pc = 0x662C;
                if g.should_yield() { return; }
            }
            0x662C => {
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(8); g.a = 0x17;
                g.tick(16); g.push16(0x6634); g.pc = 0x3EB4; return;
            }
            0x6634 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xAD;
                g.tick(16);
                g.pc = 0x2238;
                return;
            }
            0x663E => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x665F => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x666F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x666D;
                if g.should_yield() { return; }
                continue;
            }
            0x666D => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x666F => {
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6675;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6673;
                if g.should_yield() { return; }
                continue;
            }
            0x6673 => {
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6675 => {
                g.tick(8); g.alu_cp(0x08);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x667B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6679;
                if g.should_yield() { return; }
                continue;
            }
            0x6679 => {
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x667B => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x667D => {
                g.tick(8); g.b = 0x45;
                g.tick(16); g.push16(0x6682); g.pc = 0x3422; return;
            }
            0x6682 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x668A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6684;
                if g.should_yield() { return; }
                continue;
            }
            0x6684 => {
                g.tick(12); g.set_hl(0x66DF);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x668A => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x66E5);
                g.tick(16); g.push16(0x6695); g.pc = 0x3C36; return;
            }
            0x6695 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.write8(0xCC2A, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCC29, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCC28, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xCC24, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC25, g.a);
                g.tick(16); g.push16(0x66B3); g.pc = 0x67DB; return;
            }
            0x66B3 => {
                g.tick(12); g.set_hl(0xC3C8);
                g.tick(12); g.set_bc(0x0810);
                g.tick(16); g.push16(0x66BC); g.pc = 0x16F0; return;
            }
            0x66BC => {
                g.tick(16); g.push16(0x66BF); g.pc = 0x66EF; return;
            }
            0x66BF => {
                g.tick(16); g.push16(0x66C2); g.pc = 0x231C; return;
            }
            0x66C2 => {
                g.tick(12); g.set_hl(0x66EA);
                g.tick(16); g.push16(0x66C8); g.pc = 0x3C36; return;
            }
            0x66C8 => {
                g.tick(16); g.push16(0x66CB); g.pc = 0x3AAB; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_14_66cb(g: &mut Gb) {
    loop {
        match g.pc {
            0x66CB => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x66D9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x66CF;
                if g.should_yield() { return; }
                continue;
            }
            0x66CF => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x66D9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x66D6;
                if g.should_yield() { return; }
                continue;
            }
            0x66D6 => {
                g.tick(16); g.push16(0x66D9); g.pc = 0x6826; return;
            }
            0x66D9 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x66EF => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(8); g.alu_sub(0x03);
                g.tick(12); g.write8(0xD12E, g.a);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0x67AE);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD13C);
                g.tick(16); g.push16(0x670A); g.pc = 0x3816; return;
            }
            0x670A => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.set_de(0xD140);
                g.tick(12); g.set_bc(0x0006);
                g.tick(16); g.push16(0x6717); g.pc = 0x00B1; return;
            }
            0x6717 => {
                g.tick(12); g.a = g.read8(0xD12E);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x674D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x671E;
                if g.should_yield() { return; }
                continue;
            }
            0x671E => {
                g.tick(12); g.a = g.read8(0xD13C);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x6727); g.pc = 0x2EC4; return;
            }
            0x6727 => {
                g.tick(12); g.set_hl(0xC3F2);
                g.tick(16); g.push16(0x672D); g.pc = 0x1723; return;
            }
            0x672D => {
                g.tick(12); g.a = g.read8(0xD13D);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x6736); g.pc = 0x2EC4; return;
            }
            0x6736 => {
                g.tick(12); g.set_hl(0xC41A);
                g.tick(16); g.push16(0x673C); g.pc = 0x1723; return;
            }
            0x673C => {
                g.tick(12); g.a = g.read8(0xD13E);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x6745); g.pc = 0x2EC4; return;
            }
            0x6745 => {
                g.tick(12); g.set_hl(0xC442);
                g.tick(16); g.push16(0x674B); g.pc = 0x1723; return;
            }
            0x674B => {
                g.tick(12);
                g.pc = 0x677A;
                if g.should_yield() { return; }
                continue;
            }
            0x674D => {
                g.tick(12); g.a = g.read8(0xD13C);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x6756); g.pc = 0x2E93; return;
            }
            0x6756 => {
                g.tick(12); g.set_hl(0xC3F2);
                g.tick(16); g.push16(0x675C); g.pc = 0x1723; return;
            }
            0x675C => {
                g.tick(12); g.a = g.read8(0xD13D);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x6765); g.pc = 0x2E93; return;
            }
            0x6765 => {
                g.tick(12); g.set_hl(0xC41A);
                g.tick(16); g.push16(0x676B); g.pc = 0x1723; return;
            }
            0x676B => {
                g.tick(12); g.a = g.read8(0xD13E);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x6774); g.pc = 0x2E93; return;
            }
            0x6774 => {
                g.tick(12); g.set_hl(0xC442);
                g.tick(16); g.push16(0x677A); g.pc = 0x1723; return;
            }
            0x677A => {
                g.tick(12); g.set_hl(0xC46A);
                g.tick(12); g.set_de(0x67A4);
                g.tick(16); g.push16(0x6783); g.pc = 0x1723; return;
            }
            0x6783 => {
                g.tick(12); g.set_de(0xD140);
                g.tick(12); g.set_hl(0xC411);
                g.tick(8); g.c = 0x82;
                g.tick(16); g.push16(0x678E); g.pc = 0x13AD; return;
            }
            0x678E => {
                g.tick(12); g.set_de(0xD142);
                g.tick(12); g.set_hl(0xC439);
                g.tick(8); g.c = 0x82;
                g.tick(16); g.push16(0x6799); g.pc = 0x13AD; return;
            }
            0x6799 => {
                g.tick(12); g.set_de(0xD144);
                g.tick(12); g.set_hl(0xC461);
                g.tick(8); g.c = 0x82;
                g.tick(16);
                g.pc = 0x13AD;
                return;
            }
            0x67DB => {
                g.tick(12); g.set_hl(0xC3AB);
                g.tick(12); g.set_bc(0x0107);
                g.tick(16); g.push16(0x67E4); g.pc = 0x16F0; return;
            }
            0x67E4 => {
                g.tick(16); g.push16(0x67E7); g.pc = 0x231C; return;
            }
            0x67E7 => {
                g.tick(12); g.set_hl(0xC3AC);
                g.tick(12); g.set_de(0x6805);
                g.tick(16); g.push16(0x67F0); g.pc = 0x1723; return;
            }
            0x67F0 => {
                g.tick(12); g.set_hl(0xC3C1);
                g.tick(12); g.set_de(0x680A);
                g.tick(16); g.push16(0x67F9); g.pc = 0x1723; return;
            }
            0x67F9 => {
                g.tick(12); g.set_hl(0xC3C1);
                g.tick(12); g.set_de(0xD5A3);
                g.tick(8); g.c = 0x82;
                g.tick(16); g.push16(0x6804); g.pc = 0x13AD; return;
            }
            0x6804 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6811 => {
                g.tick(12); g.a = g.read8(0xD138);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0xD140);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF9F, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFFA0, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFFA1, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6826 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(12); g.write8(0xD138, g.a);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0xD13C);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.a = g.read8(0xD12E);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6843;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x683E;
                if g.should_yield() { return; }
                continue;
            }
            0x683E => {
                g.tick(16); g.push16(0x6841); g.pc = 0x2EC4; return;
            }
            0x6841 => {
                g.tick(12);
                g.pc = 0x6846;
                if g.should_yield() { return; }
                continue;
            }
            0x6843 => {
                g.tick(16); g.push16(0x6846); g.pc = 0x2E93; return;
            }
            0x6846 => {
                g.tick(12); g.set_hl(0x68C0);
                g.tick(16); g.push16(0x684C); g.pc = 0x3C36; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_14_684c(g: &mut Gb) {
    loop {
        match g.pc {
            0x684C => {
                g.tick(16); g.push16(0x684F); g.pc = 0x35EF; return;
            }
            0x684F => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x68AB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6855;
                if g.should_yield() { return; }
                continue;
            }
            0x6855 => {
                g.tick(16); g.push16(0x6858); g.pc = 0x6811; return;
            }
            0x6858 => {
                g.tick(16); g.push16(0x685B); g.pc = 0x35CE; return;
            }
            0x685B => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x68A5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x685D;
                if g.should_yield() { return; }
                continue;
            }
            0x685D => {
                g.tick(12); g.a = g.read8(0xD12E);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6872;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6864;
                if g.should_yield() { return; }
                continue;
            }
            0x6864 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16); g.push16(0x686E); g.pc = 0x3E3F; return;
            }
            0x686E => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x689F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6870;
                if g.should_yield() { return; }
                continue;
            }
            0x6870 => {
                g.tick(12);
                g.pc = 0x688C;
                if g.should_yield() { return; }
                continue;
            }
            0x6872 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x687C); g.pc = 0x68D7; return;
            }
            0x687C => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16); g.push16(0x6882); g.pc = 0x3E59; return;
            }
            0x6882 => {
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCCD3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x688A); g.pc = 0x3852; return;
                }
                g.tick(12);
                g.pc = 0x688A;
                if g.should_yield() { return; }
                continue;
            }
            0x688A => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x688C;
                if g.should_yield() { return; }
                continue;
            }
            0x688C => {
                g.tick(16); g.push16(0x688F); g.pc = 0x6811; return;
            }
            0x688F => {
                g.tick(12); g.set_hl(0xFFA1);
                g.tick(12); g.set_de(0xD5A4);
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0x0C;
                g.tick(16); g.push16(0x689C); g.pc = 0x3EB4; return;
            }
            0x689C => {
                g.tick(16);
                g.pc = 0x67DB;
                return;
            }
            0x689F => {
                g.tick(12); g.set_hl(0x68CB);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x68A5 => {
                g.tick(12); g.set_hl(0x68C5);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x68AB => {
                g.tick(12); g.set_hl(0x68D1);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x68D7 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0x68EA);
                g.pc = 0x68DE;
                if g.should_yield() { return; }
            }
            0x68DE => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x68E5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x68E2;
                if g.should_yield() { return; }
                continue;
            }
            0x68E2 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x68DE;
                if g.should_yield() { return; }
                continue;
            }
            0x68E5 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x68F6 => {
                g.tick(16); g.push16(0x68F9); g.pc = 0x3C29; return;
            }
            0x68F9 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x6968 => {
                g.tick(16); g.push16(0x696B); g.pc = 0x3C29; return;
            }
            0x696B => {
                g.tick(8); g.a = 0x39;
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x6975 => {
                g.tick(16); g.push16(0x6978); g.pc = 0x3C29; return;
            }
            0x6978 => {
                g.tick(8); g.a = 0x3A;
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x6982 => {
                g.tick(16); g.push16(0x6985); g.pc = 0x3C29; return;
            }
            0x6985 => {
                g.tick(8); g.a = 0x38;
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x698F => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6995;
                if g.should_yield() { return; }
                continue;
            }
            0x6995 => {
                g.tick(16); g.push16(0x6998); g.pc = 0x3C29; return;
            }
            0x6998 => {
                g.tick(8); g.a = 0x29;
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x778E => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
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

