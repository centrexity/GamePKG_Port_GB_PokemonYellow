// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x12 (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_12_4ee0(g: &mut Gb) {
    loop {
        match g.pc {
            0x4EE0 => {
                g.tick(16); g.push16(0x4EE3); g.pc = 0x3273; return;
            }
            0x4EE3 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.write8(0xFFB3, g.a);
                g.tick(8); g.write8(0xFFB2, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD65E, g.a);
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4F02 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_hl(0x4F2D);
                g.tick(16); g.push16(0x4F0D); g.pc = 0x3C36; return;
            }
            0x4F0D => {
                g.tick(16); g.push16(0x4F10); g.pc = 0x373E; return;
            }
            0x4F10 => {
                g.tick(8); g.a = 0xAD;
                g.tick(16); g.push16(0x4F15); g.pc = 0x2238; return;
            }
            0x4F15 => {
                g.tick(16); g.push16(0x4F18); g.pc = 0x373E; return;
            }
            0x4F18 => {
                g.tick(12); g.set_hl(0xD77D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x43;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0208);
                g.tick(8); g.a = 0x17;
                g.tick(16); g.push16(0x4F2A); g.pc = 0x3EB4; return;
            }
            0x4F2A => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4F32 => {
                g.tick(8); g.a = 0x9D;
                g.tick(16); g.push16(0x4F37); g.pc = 0x2238; return;
            }
            0x4F37 => {
                g.tick(16); g.push16(0x4F3A); g.pc = 0x373E; return;
            }
            0x4F3A => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4F42 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC3AB);
                g.tick(12); g.set_bc(0x0507);
                g.tick(16); g.push16(0x4F50); g.pc = 0x16F0; return;
            }
            0x4F50 => {
                g.tick(16); g.push16(0x4F53); g.pc = 0x231C; return;
            }
            0x4F53 => {
                g.tick(12); g.set_hl(0xC3C0);
                g.tick(12); g.set_bc(0x0407);
                g.tick(16); g.push16(0x4F5C); g.pc = 0x1692; return;
            }
            0x4F5C => {
                g.tick(12); g.set_hl(0xC3D4);
                g.tick(12); g.set_de(0x4F9C);
                g.tick(16); g.push16(0x4F65); g.pc = 0x1723; return;
            }
            0x4F65 => {
                g.tick(12); g.set_hl(0xC3E8);
                g.tick(12); g.set_de(0x4FA7);
                g.tick(16); g.push16(0x4F6E); g.pc = 0x1723; return;
            }
            0x4F6E => {
                g.tick(12); g.set_hl(0xC3E8);
                g.tick(12); g.set_de(0xD346);
                g.tick(8); g.c = 0xA3;
                g.tick(16); g.push16(0x4F79); g.pc = 0x13AD; return;
            }
            0x4F79 => {
                g.tick(12); g.set_hl(0xC3FC);
                g.tick(12); g.set_de(0x4FA2);
                g.tick(16); g.push16(0x4F82); g.pc = 0x1723; return;
            }
            0x4F82 => {
                g.tick(12); g.set_hl(0xC410);
                g.tick(12); g.set_de(0x4FAF);
                g.tick(16); g.push16(0x4F8B); g.pc = 0x1723; return;
            }
            0x4F8B => {
                g.tick(12); g.set_hl(0xC413);
                g.tick(12); g.set_de(0xD5A3);
                g.tick(8); g.c = 0x82;
                g.tick(16); g.push16(0x4F96); g.pc = 0x13AD; return;
            }
            0x4F96 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4FB7 => {
                g.tick(8); g.a = 0x99;
                g.tick(8); g.write8(0xFFA0, g.a);
                g.tick(8); g.a = 0x90;
                g.tick(8); g.write8(0xFFA1, g.a);
                g.tick(16);
                g.pc = 0x35CE;
                return;
            }
            0x508B => {
                g.tick(16); g.push16(0x508E); g.pc = 0x3C29; return;
            }
            0x508E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5113 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x5174 => {
                g.tick(16); g.push16(0x5177); g.pc = 0x3C29; return;
            }
            0x5177 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5197 => {
                g.tick(12); g.set_hl(0x5F31);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x519F); g.pc = 0x3E84; return;
            }
            0x519F => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x51F4 => {
                g.tick(16); g.push16(0x51F7); g.pc = 0x3C29; return;
            }
            0x51F7 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x524F => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x52B5 => {
                g.tick(16); g.push16(0x52B8); g.pc = 0x2156; return;
            }
            0x52B8 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x52D5 => {
                g.tick(12); g.set_hl(0x618C);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x52DD); g.pc = 0x3E84; return;
            }
            0x52DD => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_12_52e7(g: &mut Gb) {
    loop {
        match g.pc {
            0x52E7 => {
                g.tick(12); g.set_hl(0x4F12);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x52EF); g.pc = 0x3E84; return;
            }
            0x52EF => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x533C => {
                g.tick(16); g.push16(0x533F); g.pc = 0x2156; return;
            }
            0x533F => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x5359 => {
                g.tick(12); g.set_hl(0x4F12);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x5361); g.pc = 0x3E84; return;
            }
            0x5361 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x53A2 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x53EA => {
                g.tick(16);
                g.pc = 0x3C2C;
                return;
            }
            0x53F6 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(8); g.a = 0x54;
                g.tick(16); g.push16(0x5400); g.pc = 0x3EB4; return;
            }
            0x5400 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5404 => {
                g.tick(12); g.a = g.read8(0xD7D5);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5432;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x540A;
                if g.should_yield() { return; }
                continue;
            }
            0x540A => {
                g.tick(8); g.a = 0x1E;
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(8); g.a = 0x47;
                g.tick(8); g.write8(0xFFDC, g.a);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x5418); g.pc = 0x2EC4; return;
            }
            0x5418 => {
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(12); g.set_de(0xCC5B);
                g.tick(12); g.set_bc(0x000D);
                g.tick(16); g.push16(0x5423); g.pc = 0x00B1; return;
            }
            0x5423 => {
                g.tick(8); g.a = 0x62;
                g.tick(16); g.push16(0x5428); g.pc = 0x3EB4; return;
            }
            0x5428 => {
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5438;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x542D;
                if g.should_yield() { return; }
                continue;
            }
            0x542D => {
                g.tick(12); g.set_hl(0xD7D5);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.pc = 0x5432;
                if g.should_yield() { return; }
            }
            0x5432 => {
                g.tick(12); g.set_hl(0x543A);
                g.tick(16); g.push16(0x5438); g.pc = 0x3C36; return;
            }
            0x5438 => {
                g.tick(12);
                g.pc = 0x5400;
                if g.should_yield() { return; }
                continue;
            }
            0x5440 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5560;
                    return;
                }
                g.tick(12);
                g.pc = 0x5448;
                if g.should_yield() { return; }
                continue;
            }
            0x5448 => {
                g.tick(12); g.a = g.read8(0xD7D7);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                g.tick(12); g.set_hl(0x545B);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5455;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5452;
                if g.should_yield() { return; }
                continue;
            }
            0x5452 => {
                g.tick(12); g.set_hl(0x5460);
                g.pc = 0x5455;
                if g.should_yield() { return; }
            }
            0x5455 => {
                g.tick(16); g.push16(0x5458); g.pc = 0x3C36; return;
            }
            0x5458 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5466 => {
                g.tick(12); g.set_hl(0x546C);
                g.tick(16);
                g.pc = 0x5560;
                return;
            }
            0x549B => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x54F7 => {
                g.tick(16);
                g.pc = 0x3C2C;
                return;
            }
            0x5501 => {
                g.tick(12); g.a = g.read8(0xD7D6);
                g.tick(4); g.op_rrca();
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x552A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5507;
                if g.should_yield() { return; }
                continue;
            }
            0x5507 => {
                g.tick(12); g.set_hl(0x5533);
                g.tick(16); g.push16(0x550D); g.pc = 0x3C36; return;
            }
            0x550D => {
                g.tick(12); g.set_bc(0xEF01);
                g.tick(16); g.push16(0x5513); g.pc = 0x3E3F; return;
            }
            0x5513 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5522;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5515;
                if g.should_yield() { return; }
                continue;
            }
            0x5515 => {
                g.tick(12); g.set_hl(0x5538);
                g.tick(16); g.push16(0x551B); g.pc = 0x3C36; return;
            }
            0x551B => {
                g.tick(12); g.set_hl(0xD7D6);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x5530;
                if g.should_yield() { return; }
                continue;
            }
            0x5522 => {
                g.tick(12); g.set_hl(0x5543);
                g.tick(16); g.push16(0x5528); g.pc = 0x3C36; return;
            }
            0x5528 => {
                g.tick(12);
                g.pc = 0x5530;
                if g.should_yield() { return; }
                continue;
            }
            0x552A => {
                g.tick(12); g.set_hl(0x553E);
                g.tick(16); g.push16(0x5530); g.pc = 0x3C36; return;
            }
            0x5530 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_12_5549(g: &mut Gb) {
    loop {
        match g.pc {
            0x5549 => {
                g.tick(12); g.set_hl(0x554F);
                g.tick(16);
                g.pc = 0x5560;
                if g.should_yield() { return; }
                continue;
            }
            0x5555 => {
                g.tick(12); g.set_hl(0x555B);
                g.tick(16);
                g.pc = 0x5560;
                if g.should_yield() { return; }
                continue;
            }
            0x5560 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x556B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5567;
                if g.should_yield() { return; }
                continue;
            }
            0x5567 => {
                g.tick(8); g.a = 0x01;
                g.tick(12);
                g.pc = 0x556F;
                if g.should_yield() { return; }
                continue;
            }
            0x556B => {
                g.tick(16); g.push16(0x556E); g.pc = 0x3C36; return;
            }
            0x556E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x556F;
                if g.should_yield() { return; }
            }
            0x556F => {
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5599 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x55E1 => {
                g.tick(16);
                g.pc = 0x3C2C;
                return;
            }
            0x55E9 => {
                g.tick(12); g.a = g.read8(0xD7DC);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x561A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55F0;
                if g.should_yield() { return; }
                continue;
            }
            0x55F0 => {
                g.tick(8); g.a = 0x32;
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(8); g.a = 0x4B;
                g.tick(8); g.write8(0xFFDC, g.a);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x55FE); g.pc = 0x2EC4; return;
            }
            0x55FE => {
                g.tick(12); g.set_hl(0xCD6D);
                g.tick(12); g.set_de(0xCC5B);
                g.tick(12); g.set_bc(0x000D);
                g.tick(16); g.push16(0x560A); g.pc = 0x00B1; return;
            }
            0x560A => {
                g.tick(8); g.a = 0x62;
                g.tick(16); g.push16(0x560F); g.pc = 0x3EB4; return;
            }
            0x560F => {
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5620;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5615;
                if g.should_yield() { return; }
                continue;
            }
            0x5615 => {
                g.tick(12); g.set_hl(0xD7DC);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.pc = 0x561A;
                if g.should_yield() { return; }
            }
            0x561A => {
                g.tick(12); g.set_hl(0x5623);
                g.tick(16); g.push16(0x5620); g.pc = 0x3C36; return;
            }
            0x5620 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5629 => {
                g.tick(12); g.set_hl(0x562F);
                g.tick(16);
                g.pc = 0x5560;
                if g.should_yield() { return; }
                continue;
            }
            0x5655 => {
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x565D); g.pc = 0x3C29; return;
            }
            0x565D => {
                g.tick(12); g.a = g.read8(0xD65F);
                g.tick(12); g.set_hl(0x5666);
                g.tick(16);
                g.pc = 0x3D93;
                return;
            }
            0x566E => {
                g.tick(16); g.push16(0x5671); g.pc = 0x56EC; return;
            }
            0x5671 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5672;
                if g.should_yield() { return; }
                continue;
            }
            0x5672 => {
                g.tick(12); g.set_hl(0x56AB);
                g.tick(16); g.push16(0x5678); g.pc = 0x34BC; return;
            }
            0x5678 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5679;
                if g.should_yield() { return; }
                continue;
            }
            0x5679 => {
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x5680); g.pc = 0x2817; return;
            }
            0x5680 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56A5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x568A;
                if g.should_yield() { return; }
                continue;
            }
            0x568A => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.a = 0x40;
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(16); g.push16(0x569C); g.pc = 0x166E; return;
            }
            0x569C => {
                g.tick(16); g.push16(0x569F); g.pc = 0x3415; return;
            }
            0x569F => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD65F, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56A5 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD65F, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56B4 => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x56B9;
                if g.should_yield() { return; }
                continue;
            }
            0x56B9 => {
                g.tick(8); g.a = 0xF0;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.pc = 0x56BE;
                if g.should_yield() { return; }
            }
            0x56BE => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x56C5); g.pc = 0x2817; return;
            }
            0x56C5 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(8); g.a = 0x10;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(16); g.push16(0x56D2); g.pc = 0x3415; return;
            }
            0x56D2 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD65F, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56D8 => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x56DD;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_12_56dd(g: &mut Gb) {
    loop {
        match g.pc {
            0x56DD => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD65F, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56EC => {
                g.tick(8); g.b = 0x06;
                g.tick(16);
                g.pc = 0x3422;
                return;
            }
            0x56F8 => {
                g.tick(16); g.push16(0x56FB); g.pc = 0x56EC; return;
            }
            0x56FB => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5705;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56FD;
                if g.should_yield() { return; }
                continue;
            }
            0x56FD => {
                g.tick(12); g.set_hl(0x5713);
                g.tick(16); g.push16(0x5703); g.pc = 0x3C36; return;
            }
            0x5703 => {
                g.tick(12);
                g.pc = 0x570B;
                if g.should_yield() { return; }
                continue;
            }
            0x5705 => {
                g.tick(12); g.set_hl(0x570E);
                g.tick(16); g.push16(0x570B); g.pc = 0x3C36; return;
            }
            0x570B => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x57A2 => {
                g.tick(16);
                g.pc = 0x3C2C;
                return;
            }
            0x57AE => {
                g.tick(12); g.set_hl(0x57B7);
                g.tick(16); g.push16(0x57B4); g.pc = 0x3C36; return;
            }
            0x57B4 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x57BD => {
                g.tick(12); g.set_hl(0x57C6);
                g.tick(16); g.push16(0x57C3); g.pc = 0x3C36; return;
            }
            0x57C3 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x57CC => {
                g.tick(12); g.set_hl(0x57D2);
                g.tick(16);
                g.pc = 0x5560;
                return;
            }
            0x57D8 => {
                g.tick(12); g.set_hl(0x57DE);
                g.tick(16);
                g.pc = 0x5560;
                return;
            }
            0x580D => {
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5815); g.pc = 0x3C29; return;
            }
            0x5815 => {
                g.tick(12); g.a = g.read8(0xD668);
                g.tick(12); g.set_hl(0x581E);
                g.tick(16);
                g.pc = 0x3D93;
                return;
            }
            0x5826 => {
                g.tick(16); g.push16(0x5829); g.pc = 0x56EC; return;
            }
            0x5829 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x582A;
                if g.should_yield() { return; }
                continue;
            }
            0x582A => {
                g.tick(12); g.set_hl(0x5863);
                g.tick(16); g.push16(0x5830); g.pc = 0x34BC; return;
            }
            0x5830 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5831;
                if g.should_yield() { return; }
                continue;
            }
            0x5831 => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x5838); g.pc = 0x2817; return;
            }
            0x5838 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x585D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5842;
                if g.should_yield() { return; }
                continue;
            }
            0x5842 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.a = 0x40;
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(16); g.push16(0x5854); g.pc = 0x166E; return;
            }
            0x5854 => {
                g.tick(16); g.push16(0x5857); g.pc = 0x3415; return;
            }
            0x5857 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD668, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x585D => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD668, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x586C => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5871;
                if g.should_yield() { return; }
                continue;
            }
            0x5871 => {
                g.tick(8); g.a = 0xF0;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.pc = 0x5876;
                if g.should_yield() { return; }
            }
            0x5876 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x587D); g.pc = 0x2817; return;
            }
            0x587D => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(8); g.a = 0x10;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(16); g.push16(0x588A); g.pc = 0x3415; return;
            }
            0x588A => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD668, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5890 => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5895;
                if g.should_yield() { return; }
                continue;
            }
            0x5895 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD668, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58A9 => {
                g.tick(16); g.push16(0x58AC); g.pc = 0x56EC; return;
            }
            0x58AC => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58B6;
                    return;
                }
                g.tick(8);
                g.pc = 0x58AE;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_12_58ae(g: &mut Gb) {
    loop {
        match g.pc {
            0x58AE => {
                g.tick(12); g.set_hl(0x58C4);
                g.tick(16); g.push16(0x58B4); g.pc = 0x3C36; return;
            }
            0x58B4 => {
                g.tick(12);
                g.pc = 0x58BC;
                if g.should_yield() { return; }
                continue;
            }
            0x58B6 => {
                g.tick(12); g.set_hl(0x58BF);
                g.tick(16); g.push16(0x58BC); g.pc = 0x3C36; return;
            }
            0x58BC => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x590C => {
                g.tick(16);
                g.pc = 0x3C2C;
                return;
            }
            0x5916 => {
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(8); g.a = 0x54;
                g.tick(16); g.push16(0x5920); g.pc = 0x3EB4; return;
            }
            0x5920 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5924 => {
                g.tick(12); g.set_hl(0x592A);
                g.tick(16);
                g.pc = 0x5560;
                return;
            }
            0x5930 => {
                g.tick(12); g.set_hl(0x5936);
                g.tick(16);
                g.pc = 0x5560;
                return;
            }
            0x595F => {
                g.tick(16); g.push16(0x5962); g.pc = 0x3C29; return;
            }
            0x5962 => {
                g.tick(12); g.set_hl(0x5994);
                g.tick(12); g.set_de(0x5972);
                g.tick(12); g.a = g.read8(0xD605);
                g.tick(16); g.push16(0x596E); g.pc = 0x30FC; return;
            }
            0x596E => {
                g.tick(12); g.write8(0xD605, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59EA => {
                g.tick(12); g.set_hl(0x5994);
                g.tick(12);
                g.pc = 0x5A11;
                if g.should_yield() { return; }
                continue;
            }
            0x59F0 => {
                g.tick(12); g.set_hl(0x59A0);
                g.tick(12);
                g.pc = 0x5A11;
                if g.should_yield() { return; }
                continue;
            }
            0x59F6 => {
                g.tick(12); g.set_hl(0x59AC);
                g.tick(12);
                g.pc = 0x5A11;
                if g.should_yield() { return; }
                continue;
            }
            0x59FC => {
                g.tick(12); g.set_hl(0x59B8);
                g.tick(12);
                g.pc = 0x5A11;
                if g.should_yield() { return; }
                continue;
            }
            0x5A02 => {
                g.tick(12); g.set_hl(0x59C4);
                g.tick(12);
                g.pc = 0x5A11;
                if g.should_yield() { return; }
                continue;
            }
            0x5A08 => {
                g.tick(12); g.set_hl(0x59D0);
                g.tick(12);
                g.pc = 0x5A11;
                if g.should_yield() { return; }
                continue;
            }
            0x5A0E => {
                g.tick(12); g.set_hl(0x59DC);
                g.pc = 0x5A11;
                if g.should_yield() { return; }
            }
            0x5A11 => {
                g.tick(16); g.push16(0x5A14); g.pc = 0x3168; return;
            }
            0x5A14 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5C8A => {
                g.tick(16); g.push16(0x5C8D); g.pc = 0x3C29; return;
            }
            0x5C8D => {
                g.tick(12); g.set_hl(0x5FB8);
                g.tick(12); g.set_de(0x5CF7);
                g.tick(12); g.a = g.read8(0xD606);
                g.tick(16); g.push16(0x5C99); g.pc = 0x30FC; return;
            }
            0x5C99 => {
                g.tick(12); g.write8(0xD606, g.a);
                g.tick(12); g.a = g.read8(0xD7F5);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5CA2;
                if g.should_yield() { return; }
                continue;
            }
            0x5CA2 => {
                g.tick(12); g.set_hl(0x5CB6);
                g.tick(16); g.push16(0x5CA8); g.pc = 0x34BC; return;
            }
            0x5CA8 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5CB0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5CAA;
                if g.should_yield() { return; }
                continue;
            }
            0x5CAA => {
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x10; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5CB0 => {
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xEF; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5CE5 => {
                g.tick(12); g.write8(0xD606, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x601C => {
                g.tick(12); g.a = g.read8(0xD7F5);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x602F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6023;
                if g.should_yield() { return; }
                continue;
            }
            0x6023 => {
                g.tick(8); g.alu_and(0x81);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6057;
                    return;
                }
                g.tick(8);
                g.pc = 0x6027;
                if g.should_yield() { return; }
                continue;
            }
            0x6027 => {
                g.tick(12); g.set_hl(0x6116);
                g.tick(16); g.push16(0x602D); g.pc = 0x3C36; return;
            }
            0x602D => {
                g.tick(12);
                g.pc = 0x605D;
                return;
            }
            0x602F => {
                g.tick(12); g.set_hl(0x610C);
                g.tick(16); g.push16(0x6035); g.pc = 0x3C36; return;
            }
            0x6035 => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x6111);
                g.tick(12); g.set_de(0x6111);
                g.tick(16); g.push16(0x6045); g.pc = 0x32F0; return;
            }
            0x6045 => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x604D); g.pc = 0x3306; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_12_604d(g: &mut Gb) {
    loop {
        match g.pc {
            0x604D => {
                g.tick(16); g.push16(0x6050); g.pc = 0x3273; return;
            }
            0x6050 => {
                g.tick(8); g.a = 0x03;
                g.tick(16); g.push16(0x6055); g.pc = 0x5CE5; return;
            }
            0x6055 => {
                g.tick(12);
                g.pc = 0x605D;
                if g.should_yield() { return; }
                continue;
            }
            0x6057 => {
                g.tick(12); g.set_hl(0x611B);
                g.tick(16); g.push16(0x605D); g.pc = 0x3C36; return;
            }
            0x605D => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6061 => {
                g.tick(12); g.set_hl(0x5FB8);
                g.tick(12);
                g.pc = 0x6070;
                if g.should_yield() { return; }
                continue;
            }
            0x6067 => {
                g.tick(12); g.set_hl(0x5FC4);
                g.tick(12);
                g.pc = 0x6070;
                if g.should_yield() { return; }
                continue;
            }
            0x606D => {
                g.tick(12); g.set_hl(0x5FD0);
                g.pc = 0x6070;
                if g.should_yield() { return; }
            }
            0x6070 => {
                g.tick(16); g.push16(0x6073); g.pc = 0x3168; return;
            }
            0x6073 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6077 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_hl(0x60AE);
                g.tick(16); g.push16(0x6082); g.pc = 0x3C36; return;
            }
            0x6082 => {
                g.tick(16); g.push16(0x6085); g.pc = 0x35EF; return;
            }
            0x6085 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60AB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x608B;
                if g.should_yield() { return; }
                continue;
            }
            0x608B => {
                g.tick(12); g.set_bc(0x2901);
                g.tick(16); g.push16(0x6091); g.pc = 0x3E3F; return;
            }
            0x6091 => {
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x60FD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6094;
                if g.should_yield() { return; }
                continue;
            }
            0x6094 => {
                g.tick(16); g.push16(0x6097); g.pc = 0x60F0; return;
            }
            0x6097 => {
                g.tick(8); g.a = 0x6F;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x60A1); g.pc = 0x3EB4; return;
            }
            0x60A1 => {
                g.tick(12); g.set_hl(0xD7F5);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x60AB); g.pc = 0x5CE5; return;
            }
            0x60AB => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x60B4 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_hl(0x60EB);
                g.tick(16); g.push16(0x60BF); g.pc = 0x3C36; return;
            }
            0x60BF => {
                g.tick(16); g.push16(0x60C2); g.pc = 0x35EF; return;
            }
            0x60C2 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60E8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60C8;
                if g.should_yield() { return; }
                continue;
            }
            0x60C8 => {
                g.tick(12); g.set_bc(0x2A01);
                g.tick(16); g.push16(0x60CE); g.pc = 0x3E3F; return;
            }
            0x60CE => {
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x60FD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x60D1;
                if g.should_yield() { return; }
                continue;
            }
            0x60D1 => {
                g.tick(16); g.push16(0x60D4); g.pc = 0x60F0; return;
            }
            0x60D4 => {
                g.tick(8); g.a = 0x70;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x60DE); g.pc = 0x3EB4; return;
            }
            0x60DE => {
                g.tick(12); g.set_hl(0xD7F5);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x60E8); g.pc = 0x5CE5; return;
            }
            0x60E8 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x60F0 => {
                g.tick(12); g.set_hl(0x60F6);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x60FD => {
                g.tick(12); g.set_hl(0x6106);
                g.tick(16); g.push16(0x6103); g.pc = 0x3C36; return;
            }
            0x6103 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6366 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x64C8 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x64CE => {
                g.tick(12); g.a = g.read8(0xD856);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x64F8;
                    return;
                }
                g.tick(8);
                g.pc = 0x64D5;
                if g.should_yield() { return; }
                continue;
            }
            0x64D5 => {
                g.tick(12); g.set_hl(0x6501);
                g.tick(16); g.push16(0x64DB); g.pc = 0x3C36; return;
            }
            0x64DB => {
                g.tick(12); g.set_bc(0xC601);
                g.tick(16); g.push16(0x64E1); g.pc = 0x3E3F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_12_64e1(g: &mut Gb) {
    loop {
        match g.pc {
            0x64E1 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x64F0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x64E3;
                if g.should_yield() { return; }
                continue;
            }
            0x64E3 => {
                g.tick(12); g.set_hl(0x6506);
                g.tick(16); g.push16(0x64E9); g.pc = 0x3C36; return;
            }
            0x64E9 => {
                g.tick(12); g.set_hl(0xD856);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x64FE;
                if g.should_yield() { return; }
                continue;
            }
            0x64F0 => {
                g.tick(12); g.set_hl(0x6511);
                g.tick(16); g.push16(0x64F6); g.pc = 0x3C36; return;
            }
            0x64F6 => {
                g.tick(12);
                g.pc = 0x64FE;
                if g.should_yield() { return; }
                continue;
            }
            0x64F8 => {
                g.tick(12); g.set_hl(0x650C);
                g.tick(16); g.push16(0x64FE); g.pc = 0x3C36; return;
            }
            0x64FE => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

