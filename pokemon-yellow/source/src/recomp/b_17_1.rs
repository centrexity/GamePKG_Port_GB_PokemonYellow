// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x17 (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_17_50ac(g: &mut Gb) {
    loop {
        match g.pc {
            0x50AC => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x50B0 => {
                g.tick(12); g.set_hl(0x4FF5);
                g.tick(16); g.push16(0x50B6); g.pc = 0x3168; return;
            }
            0x50B6 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x50BA => {
                g.tick(12); g.set_hl(0x5001);
                g.tick(16); g.push16(0x50C0); g.pc = 0x3168; return;
            }
            0x50C0 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x50C4 => {
                g.tick(12); g.a = g.read8(0xD7B2);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50D3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50CB;
                if g.should_yield() { return; }
                continue;
            }
            0x50CB => {
                g.tick(12); g.set_hl(0x50DC);
                g.tick(16); g.push16(0x50D1); g.pc = 0x3C36; return;
            }
            0x50D1 => {
                g.tick(12);
                g.pc = 0x50D9;
                if g.should_yield() { return; }
                continue;
            }
            0x50D3 => {
                g.tick(12); g.set_hl(0x50E1);
                g.tick(16); g.push16(0x50D9); g.pc = 0x3C36; return;
            }
            0x50D9 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x52FF => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x5344 => {
                g.tick(16); g.push16(0x5347); g.pc = 0x3C29; return;
            }
            0x5347 => {
                g.tick(12); g.a = g.read8(0xD837);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x534D;
                if g.should_yield() { return; }
                continue;
            }
            0x534D => {
                g.tick(12); g.set_hl(0xD7B8);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5355;
                if g.should_yield() { return; }
                continue;
            }
            0x5355 => {
                g.tick(8); g.a = 0x4C;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x542B => {
                g.tick(16); g.push16(0x542E); g.pc = 0x2156; return;
            }
            0x542E => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x5448 => {
                g.tick(12); g.set_hl(0x4F12);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x5450); g.pc = 0x3E84; return;
            }
            0x5450 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5491 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x54DE => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x54E6 => {
                g.tick(12); g.a = g.read8(0xD7C1);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5517;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54ED;
                if g.should_yield() { return; }
                continue;
            }
            0x54ED => {
                g.tick(8); g.a = 0x0A;
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(8); g.a = 0xC8;
                g.tick(8); g.write8(0xFFDC, g.a);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x54FB); g.pc = 0x2EC4; return;
            }
            0x54FB => {
                g.tick(12); g.set_hl(0xCD6D);
                g.tick(12); g.set_de(0xCC5B);
                g.tick(12); g.set_bc(0x000D);
                g.tick(16); g.push16(0x5507); g.pc = 0x00B1; return;
            }
            0x5507 => {
                g.tick(8); g.a = 0x62;
                g.tick(16); g.push16(0x550C); g.pc = 0x3EB4; return;
            }
            0x550C => {
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x551D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5512;
                if g.should_yield() { return; }
                continue;
            }
            0x5512 => {
                g.tick(12); g.set_hl(0xD7C1);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.pc = 0x5517;
                if g.should_yield() { return; }
            }
            0x5517 => {
                g.tick(12); g.set_hl(0x5520);
                g.tick(16); g.push16(0x551D); g.pc = 0x3C36; return;
            }
            0x551D => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5566 => {
                g.tick(16); g.push16(0x5569); g.pc = 0x3C29; return;
            }
            0x5569 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x55B4 => {
                g.tick(8); g.a = 0x10;
                g.tick(12); g.write8(0xD364, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x55BE => {
                g.tick(8); g.a = 0x09;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(8); g.a = 0x54;
                g.tick(16); g.push16(0x55C8); g.pc = 0x3EB4; return;
            }
            0x55C8 => {
                g.tick(12); g.set_hl(0x55BA);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x55FA => {
                g.tick(8); g.a = 0x11;
                g.tick(12); g.write8(0xD364, g.a);
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x5637 => {
                g.tick(8); g.a = 0x12;
                g.tick(12); g.write8(0xD364, g.a);
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_17_5674(g: &mut Gb) {
    loop {
        match g.pc {
            0x5674 => {
                g.tick(8); g.a = 0x12;
                g.tick(12); g.write8(0xD364, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56C6 => {
                g.tick(16); g.push16(0x56C9); g.pc = 0x56DC; return;
            }
            0x56C9 => {
                g.tick(16); g.push16(0x56CC); g.pc = 0x3C29; return;
            }
            0x56CC => {
                g.tick(12); g.set_hl(0x579E);
                g.tick(12); g.set_de(0x5790);
                g.tick(12); g.a = g.read8(0xD649);
                g.tick(16); g.push16(0x56D8); g.pc = 0x30FC; return;
            }
            0x56D8 => {
                g.tick(12); g.write8(0xD649, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56DC => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x56E4;
                if g.should_yield() { return; }
                continue;
            }
            0x56E4 => {
                g.tick(12); g.set_hl(0x5739);
                g.tick(16); g.push16(0x56EA); g.pc = 0x5742; return;
            }
            0x56EA => {
                g.tick(16); g.push16(0x56ED); g.pc = 0x576E; return;
            }
            0x56ED => {
                g.tick(12); g.a = g.read8(0xD833);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5703;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56F4;
                if g.should_yield() { return; }
                continue;
            }
            0x56F4 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x5F;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0401);
                g.tick(8); g.a = 0x17;
                g.tick(16); g.push16(0x5702); g.pc = 0x3EB4; return;
            }
            0x5702 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x5703;
                if g.should_yield() { return; }
            }
            0x5703 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5716;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5707;
                if g.should_yield() { return; }
                continue;
            }
            0x5707 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x54;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0209);
                g.tick(8); g.a = 0x17;
                g.tick(16); g.push16(0x5715); g.pc = 0x3EB4; return;
            }
            0x5715 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x5716;
                if g.should_yield() { return; }
            }
            0x5716 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5729;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x571A;
                if g.should_yield() { return; }
                continue;
            }
            0x571A => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x54;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0509);
                g.tick(8); g.a = 0x17;
                g.tick(16); g.push16(0x5728); g.pc = 0x3EB4; return;
            }
            0x5728 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x5729;
                if g.should_yield() { return; }
            }
            0x5729 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x572C;
                if g.should_yield() { return; }
                continue;
            }
            0x572C => {
                g.tick(8); g.a = 0x5F;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0605);
                g.tick(8); g.a = 0x17;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x5742 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD73E);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFE0, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x574E;
                if g.should_yield() { return; }
            }
            0x574E => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x576A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5753;
                if g.should_yield() { return; }
                continue;
            }
            0x5753 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xFFE0);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x575F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x575C;
                if g.should_yield() { return; }
                continue;
            }
            0x575C => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x574E;
                if g.should_yield() { return; }
                continue;
            }
            0x575F => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x574E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5763;
                if g.should_yield() { return; }
                continue;
            }
            0x5763 => {
                g.tick(12); g.set_hl(0xD73E);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x576A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFE0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x576E => {
                g.tick(12); g.set_hl(0xD833);
                g.tick(8); g.a = g.read8(0xFFE0);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5775;
                if g.should_yield() { return; }
                continue;
            }
            0x5775 => {
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x577C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5779;
                if g.should_yield() { return; }
                continue;
            }
            0x5779 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x577C => {
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5783;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5780;
                if g.should_yield() { return; }
                continue;
            }
            0x5780 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5783 => {
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x578A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5787;
                if g.should_yield() { return; }
                continue;
            }
            0x5787 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x578A => {
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x578D;
                if g.should_yield() { return; }
                continue;
            }
            0x578D => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x57C4 => {
                g.tick(12); g.a = g.read8(0xD837);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57E7;
                    return;
                }
                g.tick(8);
                g.pc = 0x57CB;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_17_57cb(g: &mut Gb) {
    loop {
        match g.pc {
            0x57CB => {
                g.tick(12); g.set_hl(0x57F0);
                g.tick(16); g.push16(0x57D1); g.pc = 0x3C36; return;
            }
            0x57D1 => {
                g.tick(8); g.a = 0x07;
                g.tick(16); g.push16(0x57D6); g.pc = 0x3EB4; return;
            }
            0x57D6 => {
                g.tick(16); g.push16(0x57D9); g.pc = 0x1E96; return;
            }
            0x57D9 => {
                g.tick(16); g.push16(0x57DC); g.pc = 0x3DDB; return;
            }
            0x57DC => {
                g.tick(16); g.push16(0x57DF); g.pc = 0x1EBD; return;
            }
            0x57DF => {
                g.tick(12); g.set_hl(0x57F5);
                g.tick(16); g.push16(0x57E5); g.pc = 0x3C36; return;
            }
            0x57E5 => {
                g.tick(12);
                g.pc = 0x57ED;
                if g.should_yield() { return; }
                continue;
            }
            0x57E7 => {
                g.tick(12); g.set_hl(0x57FA);
                g.tick(16); g.push16(0x57ED); g.pc = 0x3C36; return;
            }
            0x57ED => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5800 => {
                g.tick(12); g.set_hl(0x579E);
                g.tick(16); g.push16(0x5806); g.pc = 0x3168; return;
            }
            0x5806 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x580A => {
                g.tick(12); g.set_hl(0x57AA);
                g.tick(16); g.push16(0x5810); g.pc = 0x3168; return;
            }
            0x5810 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5814 => {
                g.tick(12); g.set_hl(0x57B6);
                g.tick(16); g.push16(0x581A); g.pc = 0x3168; return;
            }
            0x581A => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5915 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x591F); g.pc = 0x5932; return;
                }
                g.tick(12);
                g.pc = 0x591F;
                if g.should_yield() { return; }
                continue;
            }
            0x591F => {
                g.tick(16); g.push16(0x5922); g.pc = 0x3C29; return;
            }
            0x5922 => {
                g.tick(12); g.set_hl(0x597F);
                g.tick(12); g.set_de(0x5945);
                g.tick(12); g.a = g.read8(0xD650);
                g.tick(16); g.push16(0x592E); g.pc = 0x30FC; return;
            }
            0x592E => {
                g.tick(12); g.write8(0xD650, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5932 => {
                g.tick(12); g.a = g.read8(0xD868);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5938;
                if g.should_yield() { return; }
                continue;
            }
            0x5938 => {
                g.tick(8); g.a = 0x1D;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0604);
                g.tick(8); g.a = 0x17;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x5999 => {
                g.tick(12); g.set_hl(0x597F);
                g.tick(16); g.push16(0x599F); g.pc = 0x3168; return;
            }
            0x599F => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x59A3 => {
                g.tick(12); g.set_hl(0x598B);
                g.tick(16); g.push16(0x59A9); g.pc = 0x3168; return;
            }
            0x59A9 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5A70 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD0B4);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD082, g.a);
                g.tick(12); g.write8(0xC02A, g.a);
                g.tick(16); g.push16(0x5A85); g.pc = 0x2233; return;
            }
            0x5A85 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.a = 0x8C;
                g.tick(16); g.push16(0x5A8E); g.pc = 0x2238; return;
            }
            0x5A8E => {
                g.tick(16); g.push16(0x5A91); g.pc = 0x3DDB; return;
            }
            0x5A91 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(12); g.a = g.read8(0xCEE9);
                g.tick(12); g.write8(0xCF1C, g.a);
                g.tick(8); g.c = 0x00;
                g.tick(16); g.push16(0x5AA1); g.pc = 0x5B32; return;
            }
            0x5AA1 => {
                g.tick(12); g.a = g.read8(0xCEEA);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(16); g.push16(0x5AAD); g.pc = 0x5B37; return;
            }
            0x5AAD => {
                g.tick(12); g.set_de(0x9000);
                g.tick(12); g.set_hl(0x9310);
                g.tick(12); g.set_bc(0x0031);
                g.tick(16); g.push16(0x5AB9); g.pc = 0x15FE; return;
            }
            0x5AB9 => {
                g.tick(12); g.a = g.read8(0xCEE9);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(16); g.push16(0x5AC5); g.pc = 0x5B37; return;
            }
            0x5AC5 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.a = g.read8(0xCEE9);
                g.tick(16); g.push16(0x5ACF); g.pc = 0x118B; return;
            }
            0x5ACF => {
                g.tick(16); g.push16(0x5AD2); g.pc = 0x373E; return;
            }
            0x5AD2 => {
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0xE5;
                g.tick(16); g.push16(0x5AD9); g.pc = 0x2211; return;
            }
            0x5AD9 => {
                g.tick(8); g.c = 0x50;
                g.tick(16); g.push16(0x5ADE); g.pc = 0x372F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_17_5ade(g: &mut Gb) {
    loop {
        match g.pc {
            0x5ADE => {
                g.tick(8); g.c = 0x01;
                g.tick(16); g.push16(0x5AE3); g.pc = 0x5B32; return;
            }
            0x5AE3 => {
                g.tick(12); g.set_bc(0x0110);
                g.pc = 0x5AE6;
                if g.should_yield() { return; }
            }
            0x5AE6 => {
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x5AEA); g.pc = 0x5B78; return;
            }
            0x5AEA => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5B27;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5AEC;
                if g.should_yield() { return; }
                continue;
            }
            0x5AEC => {
                g.tick(16); g.push16(0x5AEF); g.pc = 0x5B40; return;
            }
            0x5AEF => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5AE6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5AF5;
                if g.should_yield() { return; }
                continue;
            }
            0x5AF5 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCEEC, g.a);
                g.tick(8); g.a = 0x31;
                g.tick(12); g.write8(0xCEEB, g.a);
                g.tick(16); g.push16(0x5B01); g.pc = 0x5B54; return;
            }
            0x5B01 => {
                g.tick(12); g.a = g.read8(0xCEEA);
                g.pc = 0x5B04;
                if g.should_yield() { return; }
            }
            0x5B04 => {
                g.tick(12); g.write8(0xCF1C, g.a);
                g.tick(16); g.push16(0x5B0A); g.pc = 0x2233; return;
            }
            0x5B0A => {
                g.tick(12); g.a = g.read8(0xCF1C);
                g.tick(16); g.push16(0x5B10); g.pc = 0x118B; return;
            }
            0x5B10 => {
                g.tick(8); g.c = 0x00;
                g.tick(16); g.push16(0x5B15); g.pc = 0x5B32; return;
            }
            0x5B15 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xCEEC);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5B25;
                if g.should_yield() { return; }
                continue;
            }
            0x5B25 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B27 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCEEC, g.a);
                g.tick(12); g.a = g.read8(0xCEE9);
                g.tick(12);
                g.pc = 0x5B04;
                if g.should_yield() { return; }
                continue;
            }
            0x5B32 => {
                g.tick(8); g.b = 0x0B;
                g.tick(16);
                g.pc = 0x3E05;
                return;
            }
            0x5B37 => {
                g.tick(16); g.push16(0x5B3A); g.pc = 0x132F; return;
            }
            0x5B3A => {
                g.tick(12); g.set_hl(0xC3CF);
                g.tick(16);
                g.pc = 0x1144;
                return;
            }
            0x5B40 => {
                g.tick(8); g.a = 0x31;
                g.tick(12); g.write8(0xCEEB, g.a);
                g.tick(16); g.push16(0x5B48); g.pc = 0x5B54; return;
            }
            0x5B48 => {
                g.tick(8); g.a = 0xCF;
                g.tick(12); g.write8(0xCEEB, g.a);
                g.tick(16); g.push16(0x5B50); g.pc = 0x5B54; return;
            }
            0x5B50 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B40;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B53;
                if g.should_yield() { return; }
                continue;
            }
            0x5B53 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B54 => {
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xC3CF);
                g.tick(12); g.set_bc(0x0707);
                g.tick(12); g.set_de(0x000D);
                g.pc = 0x5B61;
                if g.should_yield() { return; }
            }
            0x5B61 => {
                g.tick(8); g.push16(g.bc());
                g.pc = 0x5B62;
                if g.should_yield() { return; }
            }
            0x5B62 => {
                g.tick(12); g.a = g.read8(0xCEEB);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B62;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B6A;
                if g.should_yield() { return; }
                continue;
            }
            0x5B6A => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B61;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B6F;
                if g.should_yield() { return; }
                continue;
            }
            0x5B6F => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x5B76); g.pc = 0x3DDB; return;
            }
            0x5B76 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B78 => {
                g.tick(16); g.push16(0x5B7B); g.pc = 0x1E64; return;
            }
            0x5B7B => {
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x5B7F); g.pc = 0x381E; return;
            }
            0x5B7F => {
                g.tick(8); g.a = g.read8(0xFFB5);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.alu_and(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B8B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B86;
                if g.should_yield() { return; }
                continue;
            }
            0x5B86 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B78;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B89;
                if g.should_yield() { return; }
                continue;
            }
            0x5B89 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B8B => {
                g.tick(12); g.a = g.read8(0xCCD4);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B86;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B91;
                if g.should_yield() { return; }
                continue;
            }
            0x5B91 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B93 => {
                g.tick(16); g.push16(0x5B96); g.pc = 0x3ED7; return;
            }
            0x5B96 => {
                g.tick(12); g.set_bc(0x0005);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x5BA4); g.pc = 0x132F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_17_5ba4(g: &mut Gb) {
    loop {
        match g.pc {
            0x5BA4 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xD0BD);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD0BE);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5BAE => {
                g.tick(16); g.push16(0x5BB1); g.pc = 0x3C29; return;
            }
            0x5BB1 => {
                g.tick(8); g.a = 0x04;
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x5BBB => {
                g.tick(16); g.push16(0x5BBE); g.pc = 0x3C29; return;
            }
            0x5BBE => {
                g.tick(8); g.a = 0x03;
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x5BC4 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5BCA;
                if g.should_yield() { return; }
                continue;
            }
            0x5BCA => {
                g.tick(16); g.push16(0x5BCD); g.pc = 0x3C29; return;
            }
            0x5BCD => {
                g.tick(8); g.a = 0x0A;
                g.tick(16); g.push16(0x5BD2); g.pc = 0x3F3A; return;
            }
            0x5BD2 => {
                g.tick(8); g.a = 0x4A;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(16); g.push16(0x5BDA); g.pc = 0x118B; return;
            }
            0x5BDA => {
                g.tick(16); g.push16(0x5BDD); g.pc = 0x5C3E; return;
            }
            0x5BDD => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5BE6 => {
                g.tick(8); g.a = 0xB7;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(16); g.push16(0x5BEE); g.pc = 0x5C3E; return;
            }
            0x5BEE => {
                g.tick(16); g.push16(0x5BF1); g.pc = 0x3C29; return;
            }
            0x5BF1 => {
                g.tick(8); g.a = 0x09;
                g.tick(16); g.push16(0x5BF6); g.pc = 0x3F3A; return;
            }
            0x5BF6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5BFC => {
                g.tick(8); g.a = 0xB6;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(16); g.push16(0x5C04); g.pc = 0x5C3E; return;
            }
            0x5C04 => {
                g.tick(16); g.push16(0x5C07); g.pc = 0x3C29; return;
            }
            0x5C07 => {
                g.tick(8); g.a = 0x0B;
                g.tick(16); g.push16(0x5C0C); g.pc = 0x3F3A; return;
            }
            0x5C0C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5C12 => {
                g.tick(8); g.a = 0xA4;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(16); g.push16(0x5C1A); g.pc = 0x5C3E; return;
            }
            0x5C1A => {
                g.tick(16); g.push16(0x5C1D); g.pc = 0x3C29; return;
            }
            0x5C1D => {
                g.tick(8); g.a = 0x0C;
                g.tick(16); g.push16(0x5C22); g.pc = 0x3F3A; return;
            }
            0x5C22 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5C28 => {
                g.tick(8); g.a = 0x23;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(16); g.push16(0x5C30); g.pc = 0x5C3E; return;
            }
            0x5C30 => {
                g.tick(16); g.push16(0x5C33); g.pc = 0x3C29; return;
            }
            0x5C33 => {
                g.tick(8); g.a = 0x0D;
                g.tick(16); g.push16(0x5C38); g.pc = 0x3F3A; return;
            }
            0x5C38 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5C3E => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x5C45); g.pc = 0x3DDB; return;
            }
            0x5C45 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(16); g.push16(0x5C4B); g.pc = 0x370F; return;
            }
            0x5C4B => {
                g.tick(8); g.a = 0x11;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x5C53); g.pc = 0x3010; return;
            }
            0x5C53 => {
                g.tick(16); g.push16(0x5C56); g.pc = 0x231C; return;
            }
            0x5C56 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(16); g.push16(0x5C5F); g.pc = 0x132F; return;
            }
            0x5C5F => {
                g.tick(12); g.set_de(0x8B10);
                g.tick(16); g.push16(0x5C65); g.pc = 0x143E; return;
            }
            0x5C65 => {
                g.tick(8); g.a = 0x80;
                g.tick(8); g.write8(0xFFE1, g.a);
                g.tick(12); g.set_hl(0xC486);
                g.tick(8); g.a = 0x02;
                g.tick(16); g.push16(0x5C71); g.pc = 0x3EB4; return;
            }
            0x5C71 => {
                g.tick(16); g.push16(0x5C74); g.pc = 0x3852; return;
            }
            0x5C74 => {
                g.tick(16); g.push16(0x5C77); g.pc = 0x371B; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_17_5c77(g: &mut Gb) {
    loop {
        match g.pc {
            0x5C77 => {
                g.tick(16); g.push16(0x5C7A); g.pc = 0x3DDB; return;
            }
            0x5C7A => {
                g.tick(8); g.a = 0x90;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5C7F => {
                g.tick(16); g.push16(0x5C82); g.pc = 0x3C29; return;
            }
            0x5C82 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(16); g.push16(0x5C8D); g.pc = 0x3F3A; return;
            }
            0x5C8D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E53 => {
                g.tick(16); g.push16(0x5E56); g.pc = 0x3C29; return;
            }
            0x5E56 => {
                g.tick(8); g.a = 0x28;
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x5E60 => {
                g.tick(16); g.push16(0x5E63); g.pc = 0x3C29; return;
            }
            0x5E63 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(12); g.write8(0xCD5B, g.a);
                g.tick(12); g.a = g.read8(0xD772);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E75;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E70;
                if g.should_yield() { return; }
                continue;
            }
            0x5E70 => {
                g.tick(8); g.a = 0x28;
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x5E75 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E98;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E79;
                if g.should_yield() { return; }
                continue;
            }
            0x5E79 => {
                g.tick(12); g.a = g.read8(0xD742);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCD5B);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E87;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E83;
                if g.should_yield() { return; }
                continue;
            }
            0x5E83 => {
                g.tick(8); g.a = 0x28;
                g.tick(12);
                g.pc = 0x5EC5;
                if g.should_yield() { return; }
                continue;
            }
            0x5E87 => {
                g.tick(12); g.set_hl(0xD772);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x6D0C);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x5E94); g.pc = 0x3E84; return;
            }
            0x5E94 => {
                g.tick(8); g.a = 0x3D;
                g.tick(12);
                g.pc = 0x5EC5;
                if g.should_yield() { return; }
                continue;
            }
            0x5E98 => {
                g.tick(12); g.a = g.read8(0xCD5B);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD743);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EB9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EA2;
                if g.should_yield() { return; }
                continue;
            }
            0x5EA2 => {
                g.tick(12); g.a = g.read8(0xD744);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EB9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EA8;
                if g.should_yield() { return; }
                continue;
            }
            0x5EA8 => {
                g.tick(12); g.set_hl(0xD772);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5EB0); g.pc = 0x3E6D; return;
            }
            0x5EB0 => {
                g.tick(8); g.alu_and(0x0E);
                g.tick(12); g.write8(0xD742, g.a);
                g.tick(8); g.a = 0x40;
                g.tick(12);
                g.pc = 0x5EC5;
                if g.should_yield() { return; }
                continue;
            }
            0x5EB9 => {
                g.tick(12); g.set_hl(0xD772);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x3F;
                g.pc = 0x5EC5;
                if g.should_yield() { return; }
            }
            0x5EC5 => {
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

