// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x0F (part 5).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_0f_67fd(g: &mut Gb) {
    loop {
        match g.pc {
            0x67FD => {
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x67D4;
                    return;
                }
                g.tick(8);
                g.pc = 0x6801;
                if g.should_yield() { return; }
                continue;
            }
            0x6801 => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = g.read8(0xFF98);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x680A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6808;
                if g.should_yield() { return; }
                continue;
            }
            0x6808 => {
                g.tick(8); g.a = 0xFF;
                g.pc = 0x680A;
                if g.should_yield() { return; }
            }
            0x680A => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x680D => {
                g.tick(12); g.set_hl(0xD0D6);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6818;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6814;
                if g.should_yield() { return; }
                continue;
            }
            0x6814 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x02);
                g.pc = 0x6817;
                if g.should_yield() { return; }
            }
            0x6817 => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6818;
                if g.should_yield() { return; }
                continue;
            }
            0x6818 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF98, g.a);
                g.pc = 0x6822;
                if g.should_yield() { return; }
            }
            0x6822 => {
                g.tick(16); g.push16(0x6825); g.pc = 0x7027; return;
            }
            0x6825 => {
                g.tick(4); g.op_rrca();
                g.tick(8); g.alu_cp(0xD9);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6822;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x682A;
                if g.should_yield() { return; }
                continue;
            }
            0x682A => {
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x682F); g.pc = 0x38A5; return;
            }
            0x682F => {
                g.tick(8); g.a = 0xFF;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x6838); g.pc = 0x38B2; return;
            }
            0x6838 => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(12); g.set_hl(0xD0D6);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6842 => {
                g.tick(12); g.a = g.read8(0xCCDD);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6A12;
                    return;
                }
                g.tick(12);
                g.pc = 0x6849;
                if g.should_yield() { return; }
                continue;
            }
            0x6849 => {
                g.tick(16); g.push16(0x684C); g.pc = 0x5983; return;
            }
            0x684C => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6A12;
                    return;
                }
                g.tick(12);
                g.pc = 0x684F;
                if g.should_yield() { return; }
                continue;
            }
            0x684F => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6862;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6856;
                if g.should_yield() { return; }
                continue;
            }
            0x6856 => {
                g.tick(8); g.b = 0x01;
                g.tick(12); g.a = g.read8(0xCC3E);
                g.tick(8); g.alu_cp(0x0E);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6862;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x685F;
                if g.should_yield() { return; }
                continue;
            }
            0x685F => {
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6862;
                if g.should_yield() { return; }
                continue;
            }
            0x6862 => {
                g.tick(12); g.set_hl(0xCCD5);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD05E, g.a);
                g.tick(12); g.write8(0xCCF4, g.a);
                g.tick(8); g.a = 0x0A;
                g.tick(12); g.write8(0xD05A, g.a);
                g.tick(16); g.push16(0x6875); g.pc = 0x6A15; return;
            }
            0x6875 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6878;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6877;
                if g.should_yield() { return; }
                continue;
            }
            0x6877 => {
                g.tick(4); g.pc = g.hl(); return;
            }
            0x6878 => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6891;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x687F;
                if g.should_yield() { return; }
                continue;
            }
            0x687F => {
                g.tick(16); g.push16(0x6882); g.pc = 0x6C44; return;
            }
            0x6882 => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.tick(8); g.alu_cp(0x27);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x70A7;
                    return;
                }
                g.tick(12);
                g.pc = 0x688A;
                if g.should_yield() { return; }
                continue;
            }
            0x688A => {
                g.tick(8); g.alu_cp(0x2B);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x70A7;
                    return;
                }
                g.tick(12);
                g.pc = 0x688F;
                if g.should_yield() { return; }
                continue;
            }
            0x688F => {
                g.tick(12);
                g.pc = 0x68B1;
                if g.should_yield() { return; }
                continue;
            }
            0x6891 => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xEF; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xCFCB);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(8); g.a = 0x2F;
                g.tick(12); g.write8(0xD0B6, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD0B5, g.a);
                g.tick(16); g.push16(0x68AB); g.pc = 0x3762; return;
            }
            0x68AB => {
                g.tick(12); g.set_de(0xCD6D);
                g.tick(16); g.push16(0x68B1); g.pc = 0x3813; return;
            }
            0x68B1 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCCED, g.a);
                g.tick(16); g.push16(0x68B8); g.pc = 0x5C67; return;
            }
            0x68B8 => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.tick(12); g.set_hl(0x4000);
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x68C4); g.pc = 0x3DA7; return;
            }
            0x68C4 => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x70A7;
                    return;
                }
                g.tick(12);
                g.pc = 0x68C7;
                if g.should_yield() { return; }
                continue;
            }
            0x68C7 => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.pc = 0x68CA;
                if g.should_yield() { return; }
            }
            0x68C9 => {
                g.tick(8); g.push16(0x68CA); g.pc = 0x0008; return;
            }
            0x68CA => {
                g.tick(12); g.set_hl(0x4049);
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x68D3); g.pc = 0x3DA7; return;
            }
            0x68D3 => {
                if g.flag_c() {
                    g.tick(16); g.push16(0x68D6); g.pc = 0x70A7; return;
                }
                g.tick(12);
                g.pc = 0x68D6;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_68d6(g: &mut Gb) {
    loop {
        match g.pc {
            0x68D6 => {
                g.tick(16); g.push16(0x68D9); g.pc = 0x6E07; return;
            }
            0x68D9 => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.tick(12); g.set_hl(0x4011);
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x68E5); g.pc = 0x3DA7; return;
            }
            0x68E5 => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x6905;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x68E8;
                if g.should_yield() { return; }
                continue;
            }
            0x68E8 => {
                g.tick(16); g.push16(0x68EB); g.pc = 0x6195; return;
            }
            0x68EB => {
                g.tick(16); g.push16(0x68EE); g.pc = 0x6205; return;
            }
            0x68EE => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6908;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x68F0;
                if g.should_yield() { return; }
                continue;
            }
            0x68F0 => {
                g.tick(16); g.push16(0x68F3); g.pc = 0x6E07; return;
            }
            0x68F3 => {
                g.tick(16); g.push16(0x68F6); g.pc = 0x5FE7; return;
            }
            0x68F6 => {
                g.tick(16); g.push16(0x68F9); g.pc = 0x6E07; return;
            }
            0x68F9 => {
                g.tick(16); g.push16(0x68FC); g.pc = 0x60D7; return;
            }
            0x68FC => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6957;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x68FF;
                if g.should_yield() { return; }
                continue;
            }
            0x68FF => {
                g.tick(16); g.push16(0x6902); g.pc = 0x6517; return;
            }
            0x6902 => {
                g.tick(16); g.push16(0x6905); g.pc = 0x680D; return;
            }
            0x6905 => {
                g.tick(16); g.push16(0x6908); g.pc = 0x66F1; return;
            }
            0x6908 => {
                g.tick(12); g.a = g.read8(0xD05E);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6917;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x690E;
                if g.should_yield() { return; }
                continue;
            }
            0x690E => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.tick(8); g.alu_cp(0x07);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6926;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6915;
                if g.should_yield() { return; }
                continue;
            }
            0x6915 => {
                g.tick(12);
                g.pc = 0x6957;
                if g.should_yield() { return; }
                continue;
            }
            0x6917 => {
                g.tick(16); g.push16(0x691A); g.pc = 0x6E07; return;
            }
            0x691A => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = 0x01;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x692A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6922;
                if g.should_yield() { return; }
                continue;
            }
            0x6922 => {
                g.tick(8); g.a = 0x02;
                g.tick(12);
                g.pc = 0x692A;
                if g.should_yield() { return; }
                continue;
            }
            0x6926 => {
                g.tick(16); g.push16(0x6929); g.pc = 0x6E07; return;
            }
            0x6929 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x692A;
                if g.should_yield() { return; }
            }
            0x692A => {
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD067);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                g.tick(12); g.set_hl(0x5816);
                g.tick(8); g.b = 0x1E;
                if !g.flag_z() {
                    g.tick(16); g.push16(0x6938); g.pc = 0x3E84; return;
                }
                g.tick(12);
                g.pc = 0x6938;
                if g.should_yield() { return; }
                continue;
            }
            0x6938 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(12); g.a = g.read8(0xCFCB);
                g.tick(16); g.push16(0x6942); g.pc = 0x7093; return;
            }
            0x6942 => {
                g.tick(16); g.push16(0x6945); g.pc = 0x705F; return;
            }
            0x6945 => {
                g.tick(16); g.push16(0x6948); g.pc = 0x4EB1; return;
            }
            0x6948 => {
                g.tick(12); g.a = g.read8(0xD067);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                g.tick(12); g.set_hl(0x58B2);
                g.tick(8); g.b = 0x1E;
                if !g.flag_z() {
                    g.tick(16); g.push16(0x6955); g.pc = 0x3E84; return;
                }
                g.tick(12);
                g.pc = 0x6955;
                if g.should_yield() { return; }
                continue;
            }
            0x6955 => {
                g.tick(12);
                g.pc = 0x6975;
                if g.should_yield() { return; }
                continue;
            }
            0x6957 => {
                g.tick(16); g.push16(0x695A); g.pc = 0x6E07; return;
            }
            0x695A => {
                g.tick(8); g.c = 0x1E;
                g.tick(16); g.push16(0x695F); g.pc = 0x372F; return;
            }
            0x695F => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.tick(8); g.alu_cp(0x2B);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x696C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6966;
                if g.should_yield() { return; }
                continue;
            }
            0x6966 => {
                g.tick(8); g.alu_cp(0x27);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x696C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x696A;
                if g.should_yield() { return; }
                continue;
            }
            0x696A => {
                g.tick(12);
                g.pc = 0x6975;
                if g.should_yield() { return; }
                continue;
            }
            0x696C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(8); g.a = 0xA7;
                g.tick(16); g.push16(0x6975); g.pc = 0x7093; return;
            }
            0x6975 => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.tick(8); g.alu_cp(0x09);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6985;
                    return;
                }
                g.tick(8);
                g.pc = 0x697C;
                if g.should_yield() { return; }
                continue;
            }
            0x697C => {
                g.tick(16); g.push16(0x697F); g.pc = 0x646F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_697f(g: &mut Gb) {
    loop {
        match g.pc {
            0x697F => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6A12;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6982;
                if g.should_yield() { return; }
                continue;
            }
            0x6982 => {
                g.tick(16);
                g.pc = 0x6882;
                return;
            }
            0x6985 => {
                g.tick(8); g.alu_cp(0x53);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x698F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6989;
                if g.should_yield() { return; }
                continue;
            }
            0x6989 => {
                g.tick(16); g.push16(0x698C); g.pc = 0x64BA; return;
            }
            0x698C => {
                g.tick(16);
                g.pc = 0x6882;
                return;
            }
            0x698F => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.tick(12); g.set_hl(0x4014);
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x699B); g.pc = 0x3DA7; return;
            }
            0x699B => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x70A7;
                    return;
                }
                g.tick(12);
                g.pc = 0x699E;
                if g.should_yield() { return; }
                continue;
            }
            0x699E => {
                g.tick(12); g.a = g.read8(0xD05E);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x69B1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x69A4;
                if g.should_yield() { return; }
                continue;
            }
            0x69A4 => {
                g.tick(16); g.push16(0x69A7); g.pc = 0x5D54; return;
            }
            0x69A7 => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.tick(8); g.alu_cp(0x07);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x69C4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x69AE;
                if g.should_yield() { return; }
                continue;
            }
            0x69AE => {
                g.tick(16);
                g.pc = 0x6A12;
                if g.should_yield() { return; }
                continue;
            }
            0x69B1 => {
                g.tick(16); g.push16(0x69B4); g.pc = 0x6312; return;
            }
            0x69B4 => {
                g.tick(16); g.push16(0x69B7); g.pc = 0x5DCE; return;
            }
            0x69B7 => {
                g.tick(12); g.set_hl(0x7D25);
                g.tick(8); g.b = 0x0B;
                g.tick(16); g.push16(0x69BF); g.pc = 0x3E84; return;
            }
            0x69BF => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCCF4, g.a);
                g.pc = 0x69C4;
                if g.should_yield() { return; }
            }
            0x69C4 => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.tick(12); g.set_hl(0x4030);
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x69D0); g.pc = 0x3DA7; return;
            }
            0x69D0 => {
                if g.flag_c() {
                    g.tick(16); g.push16(0x69D3); g.pc = 0x70A7; return;
                }
                g.tick(12);
                g.pc = 0x69D3;
                if g.should_yield() { return; }
                continue;
            }
            0x69D3 => {
                g.tick(12); g.set_hl(0xD014);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x69DA;
                if g.should_yield() { return; }
                continue;
            }
            0x69DA => {
                g.tick(16); g.push16(0x69DD); g.pc = 0x6428; return;
            }
            0x69DD => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x69F9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x69E4;
                if g.should_yield() { return; }
                continue;
            }
            0x69E4 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD06E);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x691A;
                    return;
                }
                g.tick(12);
                g.pc = 0x69ED;
                if g.should_yield() { return; }
                continue;
            }
            0x69ED => {
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFB; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x6A0D);
                g.tick(16); g.push16(0x69F5); g.pc = 0x3C36; return;
            }
            0x69F5 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD05, g.a);
                g.pc = 0x69F9;
                if g.should_yield() { return; }
            }
            0x69F9 => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6A12;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x69FF;
                if g.should_yield() { return; }
                continue;
            }
            0x69FF => {
                g.tick(12); g.set_hl(0x403B);
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x6A08); g.pc = 0x3DA7; return;
            }
            0x6A08 => {
                if !g.flag_c() {
                    g.tick(16); g.push16(0x6A0B); g.pc = 0x70A7; return;
                }
                g.tick(12);
                g.pc = 0x6A0B;
                if g.should_yield() { return; }
                continue;
            }
            0x6A0B => {
                g.tick(12);
                g.pc = 0x6A12;
                if g.should_yield() { return; }
                continue;
            }
            0x6A12 => {
                g.tick(8); g.b = 0x01;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6A15 => {
                g.tick(12); g.set_hl(0xCFE8);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x07);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6A45;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6A1D;
                if g.should_yield() { return; }
                continue;
            }
            0x6A1D => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCFE8, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6A35;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6A24;
                if g.should_yield() { return; }
                continue;
            }
            0x6A24 => {
                g.tick(12); g.set_hl(0x5BAF);
                g.tick(16); g.push16(0x6A2A); g.pc = 0x3C36; return;
            }
            0x6A2A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(8); g.a = 0xBD;
                g.tick(16); g.push16(0x6A33); g.pc = 0x7093; return;
            }
            0x6A33 => {
                g.tick(12);
                g.pc = 0x6A3B;
                if g.should_yield() { return; }
                continue;
            }
            0x6A35 => {
                g.tick(12); g.set_hl(0x5BB4);
                g.tick(16); g.push16(0x6A3B); g.pc = 0x3C36; return;
            }
            0x6A3B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCCF2, g.a);
                g.tick(12); g.set_hl(0x6A12);
                g.tick(16);
                g.pc = 0x6C3E;
                return;
            }
            0x6A45 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6A59;
                    return;
                }
                g.tick(8);
                g.pc = 0x6A49;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_6a49(g: &mut Gb) {
    loop {
        match g.pc {
            0x6A49 => {
                g.tick(12); g.set_hl(0x5BB9);
                g.tick(16); g.push16(0x6A4F); g.pc = 0x3C36; return;
            }
            0x6A4F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCCF2, g.a);
                g.tick(12); g.set_hl(0x6A12);
                g.tick(16);
                g.pc = 0x6C3E;
                return;
            }
            0x6A59 => {
                g.tick(12); g.a = g.read8(0xD061);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6A6D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6A61;
                if g.should_yield() { return; }
                continue;
            }
            0x6A61 => {
                g.tick(12); g.set_hl(0x5BF5);
                g.tick(16); g.push16(0x6A67); g.pc = 0x3C36; return;
            }
            0x6A67 => {
                g.tick(12); g.set_hl(0x6A12);
                g.tick(16);
                g.pc = 0x6C3E;
                return;
            }
            0x6A6D => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(3, v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6A83;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6A75;
                if g.should_yield() { return; }
                continue;
            }
            0x6A75 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xF7; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5BC3);
                g.tick(16); g.push16(0x6A7D); g.pc = 0x3C36; return;
            }
            0x6A7D => {
                g.tick(12); g.set_hl(0x6A12);
                g.tick(16);
                g.pc = 0x6C3E;
                return;
            }
            0x6A83 => {
                g.tick(12); g.set_hl(0xD067);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6A98;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6A8A;
                if g.should_yield() { return; }
                continue;
            }
            0x6A8A => {
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5BC8);
                g.tick(16); g.push16(0x6A92); g.pc = 0x3C36; return;
            }
            0x6A92 => {
                g.tick(12); g.set_hl(0x6A12);
                g.tick(16);
                g.pc = 0x6C3E;
                return;
            }
            0x6A98 => {
                g.tick(12); g.set_hl(0xD071);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6AAF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6A9F;
                if g.should_yield() { return; }
                continue;
            }
            0x6A9F => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_and(0x0F);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6AAF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6AA5;
                if g.should_yield() { return; }
                continue;
            }
            0x6AA5 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xCCEF, g.a);
                g.tick(12); g.set_hl(0x5BCD);
                g.tick(16); g.push16(0x6AAF); g.pc = 0x3C36; return;
            }
            0x6AAF => {
                g.tick(12); g.a = g.read8(0xD066);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x6B30;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6AB6;
                if g.should_yield() { return; }
                continue;
            }
            0x6AB6 => {
                g.tick(12); g.set_hl(0xD06F);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6ACA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6ABC;
                if g.should_yield() { return; }
                continue;
            }
            0x6ABC => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5BDC);
                g.tick(16); g.push16(0x6AC7); g.pc = 0x3C36; return;
            }
            0x6AC7 => {
                g.tick(16);
                g.pc = 0x6B30;
                if g.should_yield() { return; }
                continue;
            }
            0x6ACA => {
                g.tick(12); g.set_hl(0x5BD2);
                g.tick(16); g.push16(0x6AD0); g.pc = 0x3C36; return;
            }
            0x6AD0 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(8); g.a = 0xBF;
                g.tick(16); g.push16(0x6AD9); g.pc = 0x7093; return;
            }
            0x6AD9 => {
                g.tick(16); g.push16(0x6ADC); g.pc = 0x7027; return;
            }
            0x6ADC => {
                g.tick(8); g.alu_cp(0x80);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6B30;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6AE0;
                if g.should_yield() { return; }
                continue;
            }
            0x6AE0 => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x80);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5BD7);
                g.tick(16); g.push16(0x6AED); g.pc = 0x3C36; return;
            }
            0x6AED => {
                g.tick(12); g.set_hl(0xD026);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCFF7);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCFF8);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCFCC);
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD05D, g.a);
                g.tick(8); g.a = 0x28;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x6B0F); g.pc = 0x5FE7; return;
            }
            0x6B0F => {
                g.tick(16); g.push16(0x6B12); g.pc = 0x60D7; return;
            }
            0x6B12 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD027);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x6B27); g.pc = 0x7093; return;
            }
            0x6B27 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(16); g.push16(0x6B2E); g.pc = 0x62B4; return;
            }
            0x6B2E => {
                g.tick(12);
                g.pc = 0x6B59;
                return;
            }
            0x6B30 => {
                g.tick(12); g.a = g.read8(0xCCEF);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6B45;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6B36;
                if g.should_yield() { return; }
                continue;
            }
            0x6B36 => {
                g.tick(12); g.set_hl(0xCCDD);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6B45;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6B3C;
                if g.should_yield() { return; }
                continue;
            }
            0x6B3C => {
                g.tick(16); g.push16(0x6B3F); g.pc = 0x5BFA; return;
            }
            0x6B3F => {
                g.tick(12); g.set_hl(0x6A12);
                g.tick(16);
                g.pc = 0x6C3E;
                return;
            }
            0x6B45 => {
                g.tick(12); g.set_hl(0xCFE8);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6B7C;
                    return;
                }
                g.tick(8);
                g.pc = 0x6B4C;
                if g.should_yield() { return; }
                continue;
            }
            0x6B4C => {
                g.tick(16); g.push16(0x6B4F); g.pc = 0x7027; return;
            }
            0x6B4F => {
                g.tick(8); g.alu_cp(0x3F);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6B7C;
                    return;
                }
                g.tick(8);
                g.pc = 0x6B53;
                if g.should_yield() { return; }
                continue;
            }
            0x6B53 => {
                g.tick(12); g.set_hl(0x5BBE);
                g.tick(16); g.push16(0x6B59); g.pc = 0x3C36; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_6b59(g: &mut Gb) {
    loop {
        match g.pc {
            0x6B59 => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0xCC);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xCFCC);
                g.tick(8); g.alu_cp(0x2B);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6B6D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6B67;
                if g.should_yield() { return; }
                continue;
            }
            0x6B67 => {
                g.tick(8); g.alu_cp(0x27);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6B6D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6B6B;
                if g.should_yield() { return; }
                continue;
            }
            0x6B6B => {
                g.tick(12);
                g.pc = 0x6B76;
                if g.should_yield() { return; }
                continue;
            }
            0x6B6D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(8); g.a = 0xA7;
                g.tick(16); g.push16(0x6B76); g.pc = 0x7093; return;
            }
            0x6B76 => {
                g.tick(12); g.set_hl(0x6A12);
                g.tick(16);
                g.pc = 0x6C3E;
                if g.should_yield() { return; }
                continue;
            }
            0x6B7C => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6BDA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6B83;
                if g.should_yield() { return; }
                continue;
            }
            0x6B83 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFCB, g.a);
                g.tick(12); g.set_hl(0xD0D6);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(12); g.set_hl(0xCD06);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD06E);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6BA2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6B9C;
                if g.should_yield() { return; }
                continue;
            }
            0x6B9C => {
                g.tick(12); g.set_hl(0x6A12);
                g.tick(16);
                g.pc = 0x6C3E;
                if g.should_yield() { return; }
                continue;
            }
            0x6BA2 => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5BE6);
                g.tick(16); g.push16(0x6BAD); g.pc = 0x3C36; return;
            }
            0x6BAD => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCFCD, g.a);
                g.tick(12); g.set_hl(0xCD06);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.write8(0xD0D7, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_rl(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD0D6, g.a);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6BC9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6BC4;
                if g.should_yield() { return; }
                continue;
            }
            0x6BC4 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD05E, g.a);
                g.pc = 0x6BC9;
                if g.should_yield() { return; }
            }
            0x6BC9 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x75;
                g.tick(12); g.write8(0xCFCB, g.a);
                g.tick(16); g.push16(0x6BD4); g.pc = 0x6E07; return;
            }
            0x6BD4 => {
                g.tick(12); g.set_hl(0x6908);
                g.tick(16);
                g.pc = 0x6C3E;
                if g.should_yield() { return; }
                continue;
            }
            0x6BDA => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6C09;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6BDE;
                if g.should_yield() { return; }
                continue;
            }
            0x6BDE => {
                g.tick(8); g.a = 0x25;
                g.tick(12); g.write8(0xCFCB, g.a);
                g.tick(12); g.set_hl(0x5BEB);
                g.tick(16); g.push16(0x6BE9); g.pc = 0x3C36; return;
            }
            0x6BE9 => {
                g.tick(12); g.set_hl(0xD06E);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(12); g.set_hl(0x68D6);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6C3E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6BF3;
                if g.should_yield() { return; }
                continue;
            }
            0x6BF3 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD066);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x6BFE); g.pc = 0x7027; return;
            }
            0x6BFE => {
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD06F, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16);
                g.pc = 0x6C3E;
                if g.should_yield() { return; }
                continue;
            }
            0x6C09 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6C21;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6C0E;
                if g.should_yield() { return; }
                continue;
            }
            0x6C0E => {
                g.tick(12); g.set_hl(0x5BF0);
                g.tick(16); g.push16(0x6C14); g.pc = 0x3C36; return;
            }
            0x6C14 => {
                g.tick(12); g.set_hl(0xD06E);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(12); g.set_hl(0x691A);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6C3E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6C1E;
                if g.should_yield() { return; }
                continue;
            }
            0x6C1E => {
                g.tick(16);
                g.pc = 0x6C3E;
                if g.should_yield() { return; }
                continue;
            }
            0x6C21 => {
                g.tick(12); g.a = g.read8(0xD067);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6C40;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6C29;
                if g.should_yield() { return; }
                continue;
            }
            0x6C29 => {
                g.tick(8); g.a = 0x63;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x6C31); g.pc = 0x2F4D; return;
            }
            0x6C31 => {
                g.tick(16); g.push16(0x6C34); g.pc = 0x3813; return;
            }
            0x6C34 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFCC, g.a);
                g.tick(12); g.set_hl(0x68B1);
                g.tick(16);
                g.pc = 0x6C3E;
                if g.should_yield() { return; }
                continue;
            }
            0x6C3E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6C40 => {
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6C44 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6C52;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6C4A;
                if g.should_yield() { return; }
                continue;
            }
            0x6C4A => {
                g.tick(12); g.set_de(0xCFCB);
                g.tick(12); g.a = g.read8(0xCCDD);
                g.tick(12);
                g.pc = 0x6C62;
                if g.should_yield() { return; }
                continue;
            }
            0x6C52 => {
                g.tick(12); g.set_de(0xCFD1);
                g.tick(12); g.a = g.read8(0xD732);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                g.tick(12); g.a = g.read8(0xCCD9);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6C62;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6C5F;
                if g.should_yield() { return; }
                continue;
            }
            0x6C5F => {
                g.tick(12); g.a = g.read8(0xCCDC);
                g.pc = 0x6C62;
                if g.should_yield() { return; }
            }
            0x6C62 => {
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0x4000);
                g.tick(12); g.set_bc(0x0006);
                g.tick(16); g.push16(0x6C6F); g.pc = 0x3A74; return;
            }
            0x6C6F => {
                g.tick(8); g.a = 0x0E;
                g.tick(16); g.push16(0x6C74); g.pc = 0x009D; return;
            }
            0x6C74 => {
                g.tick(8); g.a = 0x2F;
                g.tick(12); g.write8(0xD0B6, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD0B5, g.a);
                g.tick(16); g.push16(0x6C81); g.pc = 0x3762; return;
            }
            0x6C81 => {
                g.tick(12); g.set_de(0xCD6D);
                g.tick(16);
                g.pc = 0x3813;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_6c87(g: &mut Gb) {
    loop {
        match g.pc {
            0x6C87 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4C7D;
                    return;
                }
                g.tick(12);
                g.pc = 0x6C8F;
                if g.should_yield() { return; }
                continue;
            }
            0x6C8F => {
                g.tick(12); g.a = g.read8(0xCFD7);
                g.tick(12); g.write8(0xCFE4, g.a);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(16); g.push16(0x6C9B); g.pc = 0x132F; return;
            }
            0x6C9B => {
                g.tick(12); g.a = g.read8(0xD068);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                g.tick(12); g.set_hl(0xCCEB);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6CB9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6CA7;
                if g.should_yield() { return; }
                continue;
            }
            0x6CA7 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(8); g.alu_cp(0x02);
                g.tick(8); g.a = 0x98;
                g.tick(8); g.b = 0x88;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6CB9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6CB2;
                if g.should_yield() { return; }
                continue;
            }
            0x6CB2 => {
                g.tick(16); g.push16(0x6CB5); g.pc = 0x7027; return;
            }
            0x6CB5 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16); g.push16(0x6CB9); g.pc = 0x7027; return;
            }
            0x6CB9 => {
                g.tick(12); g.set_hl(0xCFF0);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(12); g.set_de(0xCFF2);
                g.tick(12); g.a = g.read8(0xD126);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xCFE5);
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x6CCF); g.pc = 0x392B; return;
            }
            0x6CCF => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6CEB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6CD7;
                if g.should_yield() { return; }
                continue;
            }
            0x6CD7 => {
                g.tick(12); g.a = g.read8(0xD068);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6D0C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6CDE;
                if g.should_yield() { return; }
                continue;
            }
            0x6CDE => {
                g.tick(12); g.a = g.read8(0xCFF3);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCFF4);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x6D0C;
                if g.should_yield() { return; }
                continue;
            }
            0x6CEB => {
                g.tick(12); g.set_hl(0xD8A4);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x6CF7); g.pc = 0x3A74; return;
            }
            0x6CF7 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCFE5, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCFE6, g.a);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.write8(0xCFE7, g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCFE8, g.a);
                g.tick(12);
                g.pc = 0x6D0C;
                if g.should_yield() { return; }
                continue;
            }
            0x6D0C => {
                g.tick(12); g.set_hl(0xD0BD);
                g.tick(12); g.set_de(0xCFE9);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6D36;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6D22;
                if g.should_yield() { return; }
                continue;
            }
            0x6D22 => {
                g.tick(12); g.set_hl(0xD8AB);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x6D2E); g.pc = 0x3A74; return;
            }
            0x6D2E => {
                g.tick(12); g.set_bc(0x0004);
                g.tick(16); g.push16(0x6D34); g.pc = 0x00B1; return;
            }
            0x6D34 => {
                g.tick(12);
                g.pc = 0x6D50;
                if g.should_yield() { return; }
                continue;
            }
            0x6D36 => {
                g.tick(12); g.set_hl(0xD0C6);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCEE9, g.a);
                g.tick(8); g.a = 0x3E;
                g.tick(16); g.push16(0x6D50); g.pc = 0x3EB4; return;
            }
            0x6D50 => {
                g.tick(12); g.set_hl(0xCFEC);
                g.tick(12); g.set_de(0xCFFC);
                g.tick(8); g.a = 0x5E;
                g.tick(16); g.push16(0x6D5B); g.pc = 0x3EB4; return;
            }
            0x6D5B => {
                g.tick(12); g.set_hl(0xD0B8);
                g.tick(12); g.set_de(0xD001);
                g.tick(8); g.b = 0x05;
                g.pc = 0x6D63;
                if g.should_yield() { return; }
            }
            0x6D63 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6D63;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6D69;
                if g.should_yield() { return; }
                continue;
            }
            0x6D69 => {
                g.tick(12); g.set_hl(0xD0BF);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.a = g.read8(0xCFD7);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x6D7A); g.pc = 0x2E93; return;
            }
            0x6D7A => {
                g.tick(12); g.set_hl(0xCD6D);
                g.tick(12); g.set_de(0xCFD9);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x6D86); g.pc = 0x00B1; return;
            }
            0x6D86 => {
                g.tick(12); g.a = g.read8(0xCFD7);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.a = 0x3A;
                g.tick(16); g.push16(0x6D91); g.pc = 0x3EB4; return;
            }
            0x6D91 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(12); g.set_hl(0xD309);
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x6DA0); g.pc = 0x3EB4; return;
            }
            0x6DA0 => {
                g.tick(12); g.set_hl(0xCFF2);
                g.tick(12); g.set_de(0xCD23);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x6DAC); g.pc = 0x00B1; return;
            }
            0x6DAC => {
                g.tick(8); g.a = 0x07;
                g.tick(8); g.b = 0x08;
                g.tick(12); g.set_hl(0xCD2E);
                g.pc = 0x6DB3;
                if g.should_yield() { return; }
            }
            0x6DB3 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6DB3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6DB7;
                if g.should_yield() { return; }
                continue;
            }
            0x6DB7 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6DB8 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6DD3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6DBF;
                if g.should_yield() { return; }
                continue;
            }
            0x6DBF => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC34, g.a);
                g.tick(12); g.set_hl(0x41CF);
                g.tick(8); g.b = 0x3D;
                g.tick(16); g.push16(0x6DCB); g.pc = 0x3E84; return;
            }
            0x6DCB => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16); g.push16(0x6DD3); g.pc = 0x16DD; return;
            }
            0x6DD3 => {
                g.tick(16); g.push16(0x6DD6); g.pc = 0x1E64; return;
            }
            0x6DD6 => {
                g.tick(8); g.a = 0x30;
                g.tick(16); g.push16(0x6DDB); g.pc = 0x3EB4; return;
            }
            0x6DDB => {
                g.tick(12); g.set_hl(0x6FE4);
                g.tick(8); g.b = 0x0F;
                g.tick(16); g.push16(0x6DE3); g.pc = 0x3E84; return;
            }
            0x6DE3 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16); g.push16(0x6DEF); g.pc = 0x0082; return;
            }
            0x6DEF => {
                g.tick(16); g.push16(0x6DF2); g.pc = 0x16DD; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_6df2(g: &mut Gb) {
    loop {
        match g.pc {
            0x6DF2 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(8); g.write8(0xFF4A, g.a);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(12); g.set_hl(0xD05F);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xD06C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6E07 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xD021);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCFF2);
                g.tick(12); g.write8(0xD021, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCFF2, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6E18 => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(12); g.set_de(0x4441);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6E2C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6E22;
                if g.should_yield() { return; }
                continue;
            }
            0x6E22 => {
                g.tick(12); g.set_de(0x44D2);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6E2C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6E29;
                if g.should_yield() { return; }
                continue;
            }
            0x6E29 => {
                g.tick(12); g.set_de(0x43B1);
                g.pc = 0x6E2C;
                if g.should_yield() { return; }
            }
            0x6E2C => {
                g.tick(8); g.a = 0x3D;
                g.tick(16); g.push16(0x6E31); g.pc = 0x36E3; return;
            }
            0x6E31 => {
                g.tick(8); g.a = 0x03;
                g.tick(16); g.push16(0x6E36); g.pc = 0x3EB4; return;
            }
            0x6E36 => {
                g.tick(12); g.set_hl(0xC300);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(8); g.b = 0x07;
                g.tick(8); g.e = 0xA0;
                g.pc = 0x6E40;
                if g.should_yield() { return; }
            }
            0x6E40 => {
                g.tick(8); g.c = 0x03;
                g.tick(8); g.d = 0x38;
                g.pc = 0x6E44;
                if g.should_yield() { return; }
            }
            0x6E44 => {
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x08;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6E44;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6E59;
                if g.should_yield() { return; }
                continue;
            }
            0x6E59 => {
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(8); g.alu_add(0x04);
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6E40;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6E66;
                if g.should_yield() { return; }
                continue;
            }
            0x6E66 => {
                g.tick(12); g.set_de(0x9310);
                g.tick(16); g.push16(0x6E6C); g.pc = 0x14C7; return;
            }
            0x6E6C => {
                g.tick(8); g.a = 0x00;
                g.tick(16); g.push16(0x6E71); g.pc = 0x3E99; return;
            }
            0x6E71 => {
                g.tick(12); g.set_hl(0x8000);
                g.tick(12); g.set_de(0xA188);
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.c = 0x31;
                g.tick(16); g.push16(0x6E7F); g.pc = 0x15FE; return;
            }
            0x6E7F => {
                g.tick(16); g.push16(0x6E82); g.pc = 0x3EA9; return;
            }
            0x6E82 => {
                g.tick(8); g.a = 0x31;
                g.tick(8); g.write8(0xFFE1, g.a);
                g.tick(12); g.set_hl(0xC405);
                g.tick(8); g.a = 0x01;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x6E8E => {
                g.tick(12); g.set_hl(0x4206);
                g.tick(8); g.b = 0x3D;
                g.tick(16); g.push16(0x6E96); g.pc = 0x3E84; return;
            }
            0x6E96 => {
                g.tick(12); g.set_hl(0x422D);
                g.tick(8); g.b = 0x3D;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x6E9E => {
                g.tick(12); g.set_hl(0x4259);
                g.tick(8); g.b = 0x3D;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x6EA6 => {
                g.tick(8); g.a = 0x01;
                g.tick(12);
                g.pc = 0x6EAB;
                if g.should_yield() { return; }
                continue;
            }
            0x6EAA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x6EAB;
                if g.should_yield() { return; }
            }
            0x6EAB => {
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(16); g.push16(0x6EB0); g.pc = 0x6EB3; return;
            }
            0x6EB0 => {
                g.tick(16);
                g.pc = 0x6EF0;
                if g.should_yield() { return; }
                continue;
            }
            0x6EB3 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6ED4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6EB8;
                if g.should_yield() { return; }
                continue;
            }
            0x6EB8 => {
                g.tick(12); g.a = g.read8(0xD017);
                g.tick(8); g.alu_and(0x40);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6EBE;
                if g.should_yield() { return; }
                continue;
            }
            0x6EBE => {
                g.tick(12); g.set_hl(0xD029);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.b); g.b = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6ED2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6ED0;
                if g.should_yield() { return; }
                continue;
            }
            0x6ED0 => {
                g.tick(8); g.b = 0x01;
                g.pc = 0x6ED2;
                if g.should_yield() { return; }
            }
            0x6ED2 => {
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6ED4 => {
                g.tick(12); g.a = g.read8(0xCFE8);
                g.tick(8); g.alu_and(0x40);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6EDA;
                if g.should_yield() { return; }
                continue;
            }
            0x6EDA => {
                g.tick(12); g.set_hl(0xCFFA);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.b); g.b = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6EEE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6EEC;
                if g.should_yield() { return; }
                continue;
            }
            0x6EEC => {
                g.tick(8); g.b = 0x01;
                g.pc = 0x6EEE;
                if g.should_yield() { return; }
            }
            0x6EEE => {
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6EF0 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F0D;
                    return;
                }
                g.tick(8);
                g.pc = 0x6EF5;
                if g.should_yield() { return; }
                continue;
            }
            0x6EF5 => {
                g.tick(12); g.a = g.read8(0xD017);
                g.tick(8); g.alu_and(0x10);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6EFB;
                if g.should_yield() { return; }
                continue;
            }
            0x6EFB => {
                g.tick(12); g.set_hl(0xD025);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.b); g.b = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F0B;
                    return;
                }
                g.tick(8);
                g.pc = 0x6F09;
                if g.should_yield() { return; }
                continue;
            }
            0x6F09 => {
                g.tick(8); g.b = 0x01;
                g.pc = 0x6F0B;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_6f0b(g: &mut Gb) {
    loop {
        match g.pc {
            0x6F0B => {
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6F0D => {
                g.tick(12); g.a = g.read8(0xCFE8);
                g.tick(8); g.alu_and(0x10);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6F13;
                if g.should_yield() { return; }
                continue;
            }
            0x6F13 => {
                g.tick(12); g.set_hl(0xCFF6);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.b); g.b = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F23;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F21;
                if g.should_yield() { return; }
                continue;
            }
            0x6F21 => {
                g.tick(8); g.b = 0x01;
                g.pc = 0x6F23;
                if g.should_yield() { return; }
            }
            0x6F23 => {
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6F25 => {
                g.tick(8); g.c = 0x00;
                g.pc = 0x6F27;
                if g.should_yield() { return; }
            }
            0x6F27 => {
                g.tick(16); g.push16(0x6F2A); g.pc = 0x6F31; return;
            }
            0x6F2A => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F27;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F30;
                if g.should_yield() { return; }
                continue;
            }
            0x6F30 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6F31 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.set_hl(0xD024);
                g.tick(12); g.set_de(0xCD12);
                g.tick(12); g.set_bc(0xCD1A);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F4C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F43;
                if g.should_yield() { return; }
                continue;
            }
            0x6F43 => {
                g.tick(12); g.set_hl(0xCFF5);
                g.tick(12); g.set_de(0xCD26);
                g.tick(12); g.set_bc(0xCD2E);
                g.pc = 0x6F4C;
                if g.should_yield() { return; }
            }
            0x6F4C => {
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6F51;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F50;
                if g.should_yield() { return; }
                continue;
            }
            0x6F50 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.pc = 0x6F51;
                if g.should_yield() { return; }
            }
            0x6F51 => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.push16(g.bc());
                g.tick(8);
                let v_r = g.cb_sla(g.c); g.c = v_r;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6F60;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F5F;
                if g.should_yield() { return; }
                continue;
            }
            0x6F5F => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x6F60;
                if g.should_yield() { return; }
            }
            0x6F60 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x7681);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_sla(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x6F7C); g.pc = 0x38A5; return;
            }
            0x6F7C => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x6F84); g.pc = 0x38B2; return;
            }
            0x6F84 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(8); g.alu_sub(0xE7);
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(8); g.alu_sbc(0x03);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x6F98;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6F90;
                if g.should_yield() { return; }
                continue;
            }
            0x6F90 => {
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(8); g.a = 0xE7;
                g.tick(8); g.write8(0xFF98, g.a);
                g.pc = 0x6F98;
                if g.should_yield() { return; }
            }
            0x6F98 => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6FA3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6FA2;
                if g.should_yield() { return; }
                continue;
            }
            0x6FA2 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.pc = 0x6FA3;
                if g.should_yield() { return; }
            }
            0x6FA3 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6FA5 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6FAB;
                if g.should_yield() { return; }
                continue;
            }
            0x6FAB => {
                g.tick(12); g.a = g.read8(0xD355);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0xD024);
                g.tick(8); g.c = 0x04;
                g.pc = 0x6FB4;
                if g.should_yield() { return; }
            }
            0x6FB4 => {
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                if g.flag_c() {
                    g.tick(16); g.push16(0x6FB9); g.pc = 0x6FC1; return;
                }
                g.tick(12);
                g.pc = 0x6FB9;
                if g.should_yield() { return; }
                continue;
            }
            0x6FB9 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6FB4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6FC0;
                if g.should_yield() { return; }
                continue;
            }
            0x6FC0 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6FC1 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.d); g.d = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.e); g.e = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.d); g.d = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.e); g.e = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.d); g.d = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.e); g.e = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.alu_sub(0xE7);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_sbc(0x03);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6FDD;
                if g.should_yield() { return; }
                continue;
            }
            0x6FDD => {
                g.tick(8); g.a = 0x03;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0xE7;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6FE4 => {
                g.tick(16); g.push16(0x6FE7); g.pc = 0x36C3; return;
            }
            0x6FE7 => {
                g.tick(8); g.a = g.read8(0xFF40);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7008;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6FEC;
                if g.should_yield() { return; }
                continue;
            }
            0x6FEC => {
                g.tick(12); g.set_hl(0x4C00);
                g.tick(12); g.set_de(0x96D0);
                g.tick(12); g.set_bc(0x0018);
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x6FFA); g.pc = 0x15D4; return;
            }
            0x6FFA => {
                g.tick(12); g.set_hl(0x4C18);
                g.tick(12); g.set_de(0x9730);
                g.tick(12); g.set_bc(0x0030);
                g.tick(8); g.a = 0x04;
                g.tick(16);
                g.pc = 0x15D4;
                return;
            }
            0x7008 => {
                g.tick(12); g.set_de(0x4C00);
                g.tick(12); g.set_hl(0x96D0);
                g.tick(12); g.set_bc(0x0403);
                g.tick(16); g.push16(0x7014); g.pc = 0x1636; return;
            }
            0x7014 => {
                g.tick(12); g.set_de(0x4C18);
                g.tick(12); g.set_hl(0x9730);
                g.tick(12); g.set_bc(0x0406);
                g.tick(16);
                g.pc = 0x1636;
                return;
            }
            0x7020 => {
                g.tick(12); g.set_hl(0x7026);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

