// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x01 (part 2).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_01_5558(g: &mut Gb) {
    loop {
        match g.pc {
            0x5558 => {
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x02);
                g.tick(8); g.c = 0x42;
                if g.flag_z() {
                    g.tick(16); g.push16(0x5561); g.pc = 0x372F; return;
                }
                g.tick(12);
                g.pc = 0x5561;
                if g.should_yield() { return; }
                continue;
            }
            0x5561 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x03);
                g.tick(8); g.a = 0x32;
                g.tick(12); g.write8(0xD12A, g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55A0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x556D;
                if g.should_yield() { return; }
                continue;
            }
            0x556D => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD12A, g.a);
                g.tick(8); g.a = 0xE1;
                g.tick(12); g.write8(0xD058, g.a);
                g.tick(16); g.push16(0x557A); g.pc = 0x16DD; return;
            }
            0x557A => {
                g.tick(16); g.push16(0x557D); g.pc = 0x3DDB; return;
            }
            0x557D => {
                g.tick(8); g.b = 0x09;
                g.tick(16); g.push16(0x5582); g.pc = 0x3E05; return;
            }
            0x5582 => {
                g.tick(12); g.set_hl(0xD354);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD357);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD357, g.a);
                g.tick(8); g.a = 0x2C;
                g.tick(16); g.push16(0x5594); g.pc = 0x3EB4; return;
            }
            0x5594 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD357, g.a);
                g.tick(8); g.a = 0x07;
                g.tick(16); g.push16(0x559D); g.pc = 0x3EB4; return;
            }
            0x559D => {
                g.tick(16);
                g.pc = 0x581E;
                return;
            }
            0x55A0 => {
                g.tick(8); g.c = 0x1F;
                g.tick(8); g.a = 0xD9;
                g.tick(16); g.push16(0x55A7); g.pc = 0x2211; return;
            }
            0x55A7 => {
                g.tick(12);
                g.pc = 0x55B6;
                if g.should_yield() { return; }
                continue;
            }
            0x55B6 => {
                g.tick(12); g.set_hl(0x5B0F);
                g.tick(8); g.b = 0x00;
                g.tick(12); g.a = g.read8(0xCC38);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4171;
                    return;
                }
                g.tick(12);
                g.pc = 0x55C3;
                if g.should_yield() { return; }
                continue;
            }
            0x55C3 => {
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); g.pc = g.hl(); return;
            }
            0x55CA => {
                g.tick(16); g.push16(0x55CD); g.pc = 0x16DD; return;
            }
            0x55CD => {
                g.tick(16); g.push16(0x55D0); g.pc = 0x3DDB; return;
            }
            0x55D0 => {
                g.tick(8); g.b = 0x09;
                g.tick(16); g.push16(0x55D5); g.pc = 0x3E05; return;
            }
            0x55D5 => {
                g.tick(16); g.push16(0x55D8); g.pc = 0x5B9A; return;
            }
            0x55D8 => {
                g.tick(16); g.push16(0x55DB); g.pc = 0x589A; return;
            }
            0x55DB => {
                g.tick(16); g.push16(0x55DE); g.pc = 0x5843; return;
            }
            0x55DE => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xCC3D);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xCC37, g.a);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.write8(0xCC2A, g.a);
                g.tick(12); g.write8(0xCC34, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC42, g.a);
                g.tick(16);
                g.pc = 0x567E;
                if g.should_yield() { return; }
                continue;
            }
            0x55F9 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC37, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(8); g.a = 0xA1;
                g.tick(12); g.write8(0xCC29, g.a);
                g.tick(12); g.a = g.read8(0xD89B);
                g.tick(12); g.write8(0xCC28, g.a);
                g.tick(8); g.a = 0x09;
                g.tick(12); g.write8(0xCC24, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC25, g.a);
                g.pc = 0x5616;
                if g.should_yield() { return; }
            }
            0x5616 => {
                g.tick(12); g.set_hl(0xFFFA);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x561E); g.pc = 0x3AAB; return;
            }
            0x561E => {
                g.tick(12); g.set_hl(0xFFFA);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x56FD;
                    return;
                }
                g.tick(12);
                g.pc = 0x5627;
                if g.should_yield() { return; }
                continue;
            }
            0x5627 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5652;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x562B;
                if g.should_yield() { return; }
                continue;
            }
            0x562B => {
                g.tick(12); g.a = g.read8(0xCC28);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x563C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5635;
                if g.should_yield() { return; }
                continue;
            }
            0x5635 => {
                g.tick(12); g.a = g.read8(0xCC28);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC26, g.a);
                g.pc = 0x563C;
                if g.should_yield() { return; }
            }
            0x563C => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD11A, g.a);
                g.tick(12); g.set_hl(0x5B54);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x5649); g.pc = 0x3E84; return;
            }
            0x5649 => {
                g.tick(12); g.set_hl(0xD8A3);
                g.tick(16); g.push16(0x564F); g.pc = 0x5876; return;
            }
            0x564F => {
                g.tick(16);
                g.pc = 0x56FD;
                return;
            }
            0x5652 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5676;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5656;
                if g.should_yield() { return; }
                continue;
            }
            0x5656 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(12); g.a = g.read8(0xCC30);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xCC31);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.a = g.read8(0xCC27);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x567E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5671;
                if g.should_yield() { return; }
                continue;
            }
            0x5671 => {
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12);
                g.pc = 0x567E;
                if g.should_yield() { return; }
                continue;
            }
            0x5676 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x56FD;
                    return;
                }
                g.tick(12);
                g.pc = 0x567B;
                if g.should_yield() { return; }
                continue;
            }
            0x567B => {
                g.tick(16);
                g.pc = 0x57D0;
                return;
            }
            0x567E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(12); g.write8(0xCC37, g.a);
                g.tick(8); g.a = 0x91;
                g.tick(12); g.write8(0xCC29, g.a);
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(12); g.write8(0xCC28, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC24, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC25, g.a);
                g.tick(12); g.set_hl(0xC3B5);
                g.tick(12); g.set_bc(0x0601);
                g.tick(16); g.push16(0x56A3); g.pc = 0x1692; return;
            }
            0x56A3 => {
                g.tick(12); g.set_hl(0xFFFA);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x56AB); g.pc = 0x3AAB; return;
            }
            0x56AB => {
                g.tick(12); g.set_hl(0xFFFA);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56B6;
                    return;
                }
                g.tick(8);
                g.pc = 0x56B3;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_56b3(g: &mut Gb) {
    loop {
        match g.pc {
            0x56B3 => {
                g.tick(16);
                g.pc = 0x56FD;
                if g.should_yield() { return; }
                continue;
            }
            0x56B6 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56D0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56BA;
                if g.should_yield() { return; }
                continue;
            }
            0x56BA => {
                g.tick(16);
                g.pc = 0x5707;
                if g.should_yield() { return; }
                continue;
            }
            0x56D0 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56F6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56D4;
                if g.should_yield() { return; }
                continue;
            }
            0x56D4 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(12); g.a = g.read8(0xCC30);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xCC31);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.a = g.read8(0xCC27);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD89B);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x56F3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56F0;
                if g.should_yield() { return; }
                continue;
            }
            0x56F0 => {
                g.tick(12); g.write8(0xCC26, g.a);
                g.pc = 0x56F3;
                if g.should_yield() { return; }
            }
            0x56F3 => {
                g.tick(16);
                g.pc = 0x55F9;
                return;
            }
            0x56F6 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56FD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56FA;
                if g.should_yield() { return; }
                continue;
            }
            0x56FA => {
                g.tick(16);
                g.pc = 0x57D0;
                return;
            }
            0x56FD => {
                g.tick(12); g.a = g.read8(0xCC49);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x56A3;
                    return;
                }
                g.tick(12);
                g.pc = 0x5704;
                if g.should_yield() { return; }
                continue;
            }
            0x5704 => {
                g.tick(16);
                g.pc = 0x5616;
                return;
            }
            0x5707 => {
                g.tick(16); g.push16(0x570A); g.pc = 0x370F; return;
            }
            0x570A => {
                g.tick(16); g.push16(0x570D); g.pc = 0x3BD9; return;
            }
            0x570D => {
                g.tick(12); g.a = g.read8(0xCC28);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x571B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5717;
                if g.should_yield() { return; }
                continue;
            }
            0x5717 => {
                g.tick(12); g.a = g.read8(0xCC28);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.pc = 0x571B;
                if g.should_yield() { return; }
            }
            0x571B => {
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_hl(0xC4B8);
                g.tick(12); g.set_bc(0x0212);
                g.tick(16); g.push16(0x5725); g.pc = 0x5B67; return;
            }
            0x5725 => {
                g.tick(12); g.set_hl(0xC4E2);
                g.tick(12); g.set_de(0x57C0);
                g.tick(16); g.push16(0x572E); g.pc = 0x1723; return;
            }
            0x572E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.write8(0xCC2A, g.a);
                g.tick(12); g.write8(0xCC34, g.a);
                g.tick(12); g.write8(0xCC28, g.a);
                g.tick(8); g.a = 0x10;
                g.tick(12); g.write8(0xCC24, g.a);
                g.pc = 0x5740;
                if g.should_yield() { return; }
            }
            0x5740 => {
                g.tick(8); g.a = 0x7F;
                g.tick(12); g.write8(0xC4EB, g.a);
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xCC29, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC25, g.a);
                g.tick(16); g.push16(0x5752); g.pc = 0x3AAB; return;
            }
            0x5752 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5764;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5756;
                if g.should_yield() { return; }
                continue;
            }
            0x5756 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5780;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x575A;
                if g.should_yield() { return; }
                continue;
            }
            0x575A => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(16); g.push16(0x5761); g.pc = 0x371B; return;
            }
            0x5761 => {
                g.tick(16);
                g.pc = 0x567E;
                return;
            }
            0x5764 => {
                g.tick(8); g.a = 0x7F;
                g.tick(12); g.write8(0xC4E1, g.a);
                g.tick(8); g.a = 0x23;
                g.tick(12); g.write8(0xCC29, g.a);
                g.tick(8); g.a = 0x0B;
                g.tick(12); g.write8(0xCC25, g.a);
                g.tick(16); g.push16(0x5776); g.pc = 0x3AAB; return;
            }
            0x5776 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5740;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x577A;
                if g.should_yield() { return; }
                continue;
            }
            0x577A => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x575A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x577E;
                if g.should_yield() { return; }
                continue;
            }
            0x577E => {
                g.tick(12);
                g.pc = 0x579A;
                if g.should_yield() { return; }
                continue;
            }
            0x5780 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD11A, g.a);
                g.tick(12); g.set_hl(0x5B54);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x5791); g.pc = 0x3E84; return;
            }
            0x5791 => {
                g.tick(16); g.push16(0x5794); g.pc = 0x5876; return;
            }
            0x5794 => {
                g.tick(16); g.push16(0x5797); g.pc = 0x371B; return;
            }
            0x5797 => {
                g.tick(16);
                g.pc = 0x567E;
                return;
            }
            0x579A => {
                g.tick(16); g.push16(0x579D); g.pc = 0x3BD9; return;
            }
            0x579D => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(12); g.write8(0xCC42, g.a);
                g.tick(16); g.push16(0x57AA); g.pc = 0x20CA; return;
            }
            0x57AA => {
                g.tick(12); g.a = g.read8(0xCC3D);
                g.tick(8); g.alu_cp(0x0F);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x55B6;
                    return;
                }
                g.tick(12);
                g.pc = 0x57B2;
                if g.should_yield() { return; }
                continue;
            }
            0x57B2 => {
                g.tick(12); g.write8(0xCD3E, g.a);
                g.tick(16); g.push16(0x57B8); g.pc = 0x5867; return;
            }
            0x57B8 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC38, g.a);
                g.tick(16);
                g.pc = 0x55B6;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_57d0(g: &mut Gb) {
    loop {
        match g.pc {
            0x57D0 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC28);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x56FD;
                    return;
                }
                g.tick(12);
                g.pc = 0x57DB;
                if g.should_yield() { return; }
                continue;
            }
            0x57DB => {
                g.tick(12); g.a = g.read8(0xCC30);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xCC31);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.a = 0x7F;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x57E6;
                if g.should_yield() { return; }
            }
            0x57E6 => {
                g.tick(8); g.a = 0xED;
                g.tick(12); g.write8(0xC4E1, g.a);
                g.pc = 0x57EB;
                if g.should_yield() { return; }
            }
            0x57EB => {
                g.tick(16); g.push16(0x57EE); g.pc = 0x381E; return;
            }
            0x57EE => {
                g.tick(8); g.a = g.read8(0xFFB5);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57EB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57F3;
                if g.should_yield() { return; }
                continue;
            }
            0x57F3 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x580A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57F7;
                if g.should_yield() { return; }
                continue;
            }
            0x57F7 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57EB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57FB;
                if g.should_yield() { return; }
                continue;
            }
            0x57FB => {
                g.tick(8); g.a = 0x7F;
                g.tick(12); g.write8(0xC4E1, g.a);
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(16);
                g.pc = 0x567E;
                return;
            }
            0x580A => {
                g.tick(8); g.a = 0xEC;
                g.tick(12); g.write8(0xC4E1, g.a);
                g.tick(8); g.a = 0x0F;
                g.tick(12); g.write8(0xCC42, g.a);
                g.tick(16); g.push16(0x5817); g.pc = 0x20CA; return;
            }
            0x5817 => {
                g.tick(12); g.a = g.read8(0xCC3D);
                g.tick(8); g.alu_cp(0x0F);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57E6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x581E;
                if g.should_yield() { return; }
                continue;
            }
            0x581E => {
                g.tick(16); g.push16(0x5821); g.pc = 0x3DD8; return;
            }
            0x5821 => {
                g.tick(12); g.set_hl(0xCFC3);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.hl());
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD72C, g.a);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD42E, g.a);
                g.tick(16); g.push16(0x5834); g.pc = 0x0ECB; return;
            }
            0x5834 => {
                g.tick(8); g.b = 0x03;
                g.tick(12); g.set_hl(0x407C);
                g.tick(16); g.push16(0x583C); g.pc = 0x3E84; return;
            }
            0x583C => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5842); g.pc = 0x1EBD; return;
            }
            0x5842 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5843 => {
                g.tick(12); g.set_hl(0xC4D7);
                g.tick(8); g.a = 0x7E;
                g.tick(12); g.set_bc(0x0031);
                g.tick(16); g.push16(0x584E); g.pc = 0x166E; return;
            }
            0x584E => {
                g.tick(12); g.set_hl(0xC4CC);
                g.tick(12); g.set_bc(0x0109);
                g.tick(16); g.push16(0x5857); g.pc = 0x5B67; return;
            }
            0x5857 => {
                g.tick(12); g.set_hl(0xC4E2);
                g.tick(12); g.set_de(0x5860);
                g.tick(16);
                g.pc = 0x1723;
                return;
            }
            0x5867 => {
                g.tick(12); g.a = g.read8(0xCC3D);
                g.tick(12); g.set_hl(0xC455);
                g.tick(12); g.set_bc(0x0014);
                g.tick(16); g.push16(0x5873); g.pc = 0x3A74; return;
            }
            0x5873 => {
                g.tick(8); g.write8(g.hl(), 0xEC);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5876 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(8); g.a = 0x36;
                g.tick(16); g.push16(0x5881); g.pc = 0x3EB4; return;
            }
            0x5881 => {
                g.tick(8); g.a = 0x37;
                g.tick(16); g.push16(0x5886); g.pc = 0x3EB4; return;
            }
            0x5886 => {
                g.tick(16); g.push16(0x5889); g.pc = 0x3DDB; return;
            }
            0x5889 => {
                g.tick(8); g.b = 0x09;
                g.tick(16); g.push16(0x588E); g.pc = 0x3E05; return;
            }
            0x588E => {
                g.tick(16); g.push16(0x5891); g.pc = 0x3DE0; return;
            }
            0x5891 => {
                g.tick(16); g.push16(0x5894); g.pc = 0x5B9A; return;
            }
            0x5894 => {
                g.tick(16); g.push16(0x5897); g.pc = 0x589A; return;
            }
            0x5897 => {
                g.tick(16);
                g.pc = 0x5843;
                if g.should_yield() { return; }
                continue;
            }
            0x589A => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x0612);
                g.tick(16); g.push16(0x58A3); g.pc = 0x5B67; return;
            }
            0x58A3 => {
                g.tick(12); g.set_hl(0xC440);
                g.tick(12); g.set_bc(0x0612);
                g.tick(16); g.push16(0x58AC); g.pc = 0x5B67; return;
            }
            0x58AC => {
                g.tick(12); g.set_hl(0xC3A5);
                g.tick(12); g.set_de(0xD157);
                g.tick(16); g.push16(0x58B5); g.pc = 0x1723; return;
            }
            0x58B5 => {
                g.tick(12); g.set_hl(0xC445);
                g.tick(12); g.set_de(0xD886);
                g.pc = 0x58BB;
                if g.should_yield() { return; }
            }
            0x58BB => {
                g.tick(16); g.push16(0x58BE); g.pc = 0x1723; return;
            }
            0x58BE => {
                g.tick(12); g.set_hl(0xC3B6);
                g.tick(12); g.set_de(0xD163);
                g.tick(16); g.push16(0x58C7); g.pc = 0x58CD; return;
            }
            0x58C7 => {
                g.tick(12); g.set_hl(0xC456);
                g.tick(12); g.set_de(0xD89C);
                g.pc = 0x58CD;
                if g.should_yield() { return; }
            }
            0x58CD => {
                g.tick(8); g.c = 0x00;
                g.pc = 0x58CF;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_58cf(g: &mut Gb) {
    loop {
        match g.pc {
            0x58CF => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x58D3;
                if g.should_yield() { return; }
                continue;
            }
            0x58D3 => {
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.write8(0xFF95, g.a);
                g.tick(16); g.push16(0x58E0); g.pc = 0x2E93; return;
            }
            0x58E0 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x58E4); g.pc = 0x1723; return;
            }
            0x58E4 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0014);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(12);
                g.pc = 0x58CF;
                if g.should_yield() { return; }
                continue;
            }
            0x58EF => {
                g.tick(8); g.c = 0x64;
                g.tick(16); g.push16(0x58F4); g.pc = 0x372F; return;
            }
            0x58F4 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC43, g.a);
                g.tick(12); g.write8(0xCC3E, g.a);
                g.tick(12); g.write8(0xCC37, g.a);
                g.tick(12); g.write8(0xCC34, g.a);
                g.tick(12); g.set_hl(0xC490);
                g.tick(12); g.set_bc(0x0412);
                g.tick(16); g.push16(0x590A); g.pc = 0x5B67; return;
            }
            0x590A => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(12); g.set_hl(0xD163);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x591B); g.pc = 0x2E93; return;
            }
            0x591B => {
                g.tick(12); g.set_hl(0xCD6D);
                g.tick(12); g.set_de(0xCD3F);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x5927); g.pc = 0x00B1; return;
            }
            0x5927 => {
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(12); g.set_hl(0xD89C);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x5938); g.pc = 0x2E93; return;
            }
            0x5938 => {
                g.tick(12); g.set_hl(0x5AD8);
                g.tick(12); g.set_bc(0xC4B9);
                g.tick(16); g.push16(0x5941); g.pc = 0x1919; return;
            }
            0x5941 => {
                g.tick(16); g.push16(0x5944); g.pc = 0x370F; return;
            }
            0x5944 => {
                g.tick(12); g.set_hl(0xC436);
                g.tick(12); g.set_bc(0x080B);
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD12B, g.a);
                g.tick(8); g.a = 0x14;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x5957); g.pc = 0x3010; return;
            }
            0x5957 => {
                g.tick(16); g.push16(0x595A); g.pc = 0x371B; return;
            }
            0x595A => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x597D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5960;
                if g.should_yield() { return; }
                continue;
            }
            0x5960 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC42, g.a);
                g.tick(12); g.set_hl(0xC490);
                g.tick(12); g.set_bc(0x0412);
                g.tick(16); g.push16(0x596E); g.pc = 0x5B67; return;
            }
            0x596E => {
                g.tick(12); g.set_hl(0xC4B9);
                g.tick(12); g.set_de(0x5AEE);
                g.tick(16); g.push16(0x5977); g.pc = 0x1723; return;
            }
            0x5977 => {
                g.tick(16); g.push16(0x597A); g.pc = 0x20CA; return;
            }
            0x597A => {
                g.tick(16);
                g.pc = 0x5ACC;
                return;
            }
            0x597D => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCC42, g.a);
                g.tick(16); g.push16(0x5985); g.pc = 0x20CA; return;
            }
            0x5985 => {
                g.tick(12); g.a = g.read8(0xCC3D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59A0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x598B;
                if g.should_yield() { return; }
                continue;
            }
            0x598B => {
                g.tick(12); g.set_hl(0xC490);
                g.tick(12); g.set_bc(0x0412);
                g.tick(16); g.push16(0x5994); g.pc = 0x5B67; return;
            }
            0x5994 => {
                g.tick(12); g.set_hl(0xC4B9);
                g.tick(12); g.set_de(0x5AEE);
                g.tick(16); g.push16(0x599D); g.pc = 0x1723; return;
            }
            0x599D => {
                g.tick(16);
                g.pc = 0x5ACC;
                return;
            }
            0x59A0 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(12); g.set_hl(0xD272);
                g.tick(16); g.push16(0x59A9); g.pc = 0x3A6A; return;
            }
            0x59A9 => {
                g.tick(12); g.set_de(0xCD41);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x59B2); g.pc = 0x00B1; return;
            }
            0x59B2 => {
                g.tick(12); g.set_hl(0xD16A);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x59BE); g.pc = 0x3A74; return;
            }
            0x59BE => {
                g.tick(12); g.set_bc(0x000C);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCD4C, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCD4D, g.a);
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(12); g.set_hl(0xD9AB);
                g.tick(16); g.push16(0x59D3); g.pc = 0x3A6A; return;
            }
            0x59D3 => {
                g.tick(12); g.set_de(0xCD4E);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x59DC); g.pc = 0x00B1; return;
            }
            0x59DC => {
                g.tick(12); g.set_hl(0xD8A3);
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x59E8); g.pc = 0x3A74; return;
            }
            0x59E8 => {
                g.tick(12); g.set_bc(0x000C);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCD59, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCD5A, g.a);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0xD163);
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(12); g.set_hl(0x430A);
                g.tick(8); g.b = 0x3D;
                g.tick(8); g.d = 0x0B;
                g.tick(16); g.push16(0x5A0F); g.pc = 0x3E84; return;
            }
            0x5A07 => {
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(8); g.b = 0x3D;
                g.tick(8); g.d = 0x0B;
                g.tick(16); g.push16(0x5A0F); g.pc = 0x3E84; return;
            }
            0x5A0F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF94, g.a);
                g.tick(16); g.push16(0x5A16); g.pc = 0x3914; return;
            }
            0x5A16 => {
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0xD89C);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.set_hl(0xD8A3);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x5A32); g.pc = 0x3A74; return;
            }
            0x5A32 => {
                g.tick(12); g.set_de(0xCF97);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x5A3B); g.pc = 0x00B1; return;
            }
            0x5A3B => {
                g.tick(16); g.push16(0x5A3E); g.pc = 0x3A48; return;
            }
            0x5A3E => {
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCCD4, g.a);
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(12); g.set_hl(0xD89C);
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCD3E, g.a);
                g.tick(8); g.a = 0x0A;
                g.tick(12); g.write8(0xCFC6, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xC0F0, g.a);
                g.tick(8); g.a = 0xE5;
                g.tick(12); g.write8(0xC0EE, g.a);
                g.tick(16); g.push16(0x5A6A); g.pc = 0x2238; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_5a6a(g: &mut Gb) {
    loop {
        match g.pc {
            0x5A6A => {
                g.tick(8); g.c = 0x64;
                g.tick(16); g.push16(0x5A6F); g.pc = 0x372F; return;
            }
            0x5A6F => {
                g.tick(16); g.push16(0x5A72); g.pc = 0x16DD; return;
            }
            0x5A72 => {
                g.tick(16); g.push16(0x5A75); g.pc = 0x36C3; return;
            }
            0x5A75 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A86;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5A7F;
                if g.should_yield() { return; }
                continue;
            }
            0x5A7F => {
                g.tick(8); g.a = 0x38;
                g.tick(16); g.push16(0x5A84); g.pc = 0x3EB4; return;
            }
            0x5A84 => {
                g.tick(12);
                g.pc = 0x5A8B;
                if g.should_yield() { return; }
                continue;
            }
            0x5A86 => {
                g.tick(8); g.a = 0x2F;
                g.tick(16); g.push16(0x5A8B); g.pc = 0x3EB4; return;
            }
            0x5A8B => {
                g.tick(12); g.set_hl(0x6DB8);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x5A93); g.pc = 0x3E84; return;
            }
            0x5A93 => {
                g.tick(16); g.push16(0x5A96); g.pc = 0x16DD; return;
            }
            0x5A96 => {
                g.tick(16); g.push16(0x5A99); g.pc = 0x5B9A; return;
            }
            0x5A99 => {
                g.tick(16); g.push16(0x5A9C); g.pc = 0x20CA; return;
            }
            0x5A9C => {
                g.tick(8); g.c = 0x28;
                g.tick(16); g.push16(0x5AA1); g.pc = 0x372F; return;
            }
            0x5AA1 => {
                g.tick(16); g.push16(0x5AA4); g.pc = 0x3DDB; return;
            }
            0x5AA4 => {
                g.tick(8); g.b = 0x09;
                g.tick(16); g.push16(0x5AA9); g.pc = 0x3E05; return;
            }
            0x5AA9 => {
                g.tick(12); g.set_hl(0xC490);
                g.tick(12); g.set_bc(0x0412);
                g.tick(16); g.push16(0x5AB2); g.pc = 0x5B67; return;
            }
            0x5AB2 => {
                g.tick(12); g.set_hl(0xC4B9);
                g.tick(12); g.set_de(0x5ADD);
                g.tick(16); g.push16(0x5ABB); g.pc = 0x1723; return;
            }
            0x5ABB => {
                g.tick(8); g.a = 0x50;
                g.tick(16); g.push16(0x5AC0); g.pc = 0x3EB4; return;
            }
            0x5AC0 => {
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x5AC5); g.pc = 0x372F; return;
            }
            0x5AC5 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC38, g.a);
                g.tick(16);
                g.pc = 0x53D2;
                return;
            }
            0x5ACC => {
                g.tick(8); g.c = 0x64;
                g.tick(16); g.push16(0x5AD1); g.pc = 0x372F; return;
            }
            0x5AD1 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC38, g.a);
                g.tick(16);
                g.pc = 0x55B6;
                return;
            }
            0x5B13 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B29;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B1A;
                if g.should_yield() { return; }
                continue;
            }
            0x5B1A => {
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B29;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B1E;
                if g.should_yield() { return; }
                continue;
            }
            0x5B1E => {
                g.tick(8); g.alu_cp(0x05);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5B21;
                if g.should_yield() { return; }
                continue;
            }
            0x5B21 => {
                g.tick(8); g.a = 0x4D;
                g.tick(16); g.push16(0x5B26); g.pc = 0x3EB4; return;
            }
            0x5B26 => {
                g.tick(16);
                g.pc = 0x1D10;
                return;
            }
            0x5B29 => {
                g.tick(16); g.push16(0x5B2C); g.pc = 0x53A5; return;
            }
            0x5B2C => {
                g.tick(12); g.set_hl(0x7670);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD52E, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD52D, g.a);
                g.tick(8); g.a = 0x1B;
                g.tick(12); g.write8(0xD52A, g.a);
                g.tick(12); g.set_hl(0x4B5E);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD530, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD52F, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD886, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD12A, g.a);
                g.tick(8); g.write8(0xFFB5, g.a);
                g.tick(8); g.a = 0x0A;
                g.tick(12); g.write8(0xCFC6, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xC0F0, g.a);
                g.tick(8); g.a = 0xCA;
                g.tick(12); g.write8(0xC0EE, g.a);
                g.tick(16);
                g.pc = 0x2238;
                return;
            }
            0x5B54 => {
                g.tick(8); g.alu_add(0xCF);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xC0F0, g.a);
                g.tick(8); g.a = 0xCA;
                g.tick(12); g.write8(0xC0EE, g.a);
                g.tick(16);
                g.pc = 0x2238;
                return;
            }
            0x5B63 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B64 => {
                g.tick(16); g.push16(0x5B67); g.pc = 0x3ED7; return;
            }
            0x5B67 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = 0x78;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(16); g.push16(0x5B6F); g.pc = 0x5B94; return;
            }
            0x5B6F => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0x0014);
                g.tick(8); g.alu_add_hl(g.de());
                g.pc = 0x5B76;
                if g.should_yield() { return; }
            }
            0x5B76 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = 0x7B;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x7F;
                g.tick(16); g.push16(0x5B7F); g.pc = 0x5B94; return;
            }
            0x5B7F => {
                g.tick(8); g.write8(g.hl(), 0x77);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0x0014);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B76;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B89;
                if g.should_yield() { return; }
                continue;
            }
            0x5B89 => {
                g.tick(8); g.a = 0x7C;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x76;
                g.tick(16); g.push16(0x5B91); g.pc = 0x5B94; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_5b91(g: &mut Gb) {
    loop {
        match g.pc {
            0x5B91 => {
                g.tick(8); g.write8(g.hl(), 0x7D);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B94 => {
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.pc = 0x5B95;
                if g.should_yield() { return; }
            }
            0x5B95 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B95;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B99;
                if g.should_yield() { return; }
                continue;
            }
            0x5B99 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B9A => {
                g.tick(12); g.set_de(0x5C24);
                g.tick(12); g.set_hl(0x9760);
                g.tick(12); g.set_bc(0x3D09);
                g.tick(16);
                g.pc = 0x15FE;
                return;
            }
            0x5BA6 => {
                g.tick(16); g.push16(0x5BA9); g.pc = 0x5CB1; return;
            }
            0x5BA9 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD087, g.a);
                g.tick(16); g.push16(0x5BB4); g.pc = 0x5DFB; return;
            }
            0x5BB4 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5BBB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BB6;
                if g.should_yield() { return; }
                continue;
            }
            0x5BB6 => {
                g.tick(8); g.a = 0x52;
                g.tick(16); g.push16(0x5BBB); g.pc = 0x3EB4; return;
            }
            0x5BBB => {
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x5BC0); g.pc = 0x372F; return;
            }
            0x5BC0 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD12A, g.a);
                g.tick(12); g.set_hl(0xCC2B);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xD07B, g.a);
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5BD6); g.pc = 0x16DD; return;
            }
            0x5BD6 => {
                g.tick(16); g.push16(0x5BD9); g.pc = 0x3E03; return;
            }
            0x5BD9 => {
                g.tick(16); g.push16(0x5BDC); g.pc = 0x36A3; return;
            }
            0x5BDC => {
                g.tick(16); g.push16(0x5BDF); g.pc = 0x3683; return;
            }
            0x5BDF => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD087);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BFF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BEB;
                if g.should_yield() { return; }
                continue;
            }
            0x5BEB => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x060D);
                g.tick(16); g.push16(0x5BF4); g.pc = 0x16F0; return;
            }
            0x5BF4 => {
                g.tick(12); g.set_hl(0xC3CA);
                g.tick(12); g.set_de(0x5D06);
                g.tick(16); g.push16(0x5BFD); g.pc = 0x1723; return;
            }
            0x5BFD => {
                g.tick(12);
                g.pc = 0x5C11;
                if g.should_yield() { return; }
                continue;
            }
            0x5BFF => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x040D);
                g.tick(16); g.push16(0x5C08); g.pc = 0x16F0; return;
            }
            0x5C08 => {
                g.tick(12); g.set_hl(0xC3CA);
                g.tick(12); g.set_de(0x5D0F);
                g.tick(16); g.push16(0x5C11); g.pc = 0x1723; return;
            }
            0x5C11 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5C19); g.pc = 0x231C; return;
            }
            0x5C19 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.write8(0xCC2A, g.a);
                g.tick(12); g.write8(0xCC34, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC25, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC24, g.a);
                g.tick(8); g.a = 0x0B;
                g.pc = 0x5C2D;
                if g.should_yield() { return; }
            }
            0x5C22 => {
                if g.flag_z() {
                    g.tick(16); g.push16(0x5C25); g.pc = 0xEA3C; return;
                }
                g.tick(12);
                g.pc = 0x5C25;
                if g.should_yield() { return; }
                continue;
            }
            0x5C25 => {
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                if g.flag_z() {
                    g.tick(16); g.push16(0x5C29); g.pc = 0xEA3C; return;
                }
                g.tick(12);
                g.pc = 0x5C29;
                if g.should_yield() { return; }
                continue;
            }
            0x5C29 => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                if g.flag_z() {
                    g.tick(16); g.push16(0x5C2D); g.pc = 0x0B3E; return;
                }
                g.tick(12);
                g.pc = 0x5C2D;
                if g.should_yield() { return; }
                continue;
            }
            0x5C2D => {
                g.tick(12); g.write8(0xCC29, g.a);
                g.tick(12); g.a = g.read8(0xD087);
                g.tick(12); g.write8(0xCC28, g.a);
                g.pc = 0x5C36;
                if g.should_yield() { return; }
            }
            0x5C36 => {
                g.tick(16); g.push16(0x5C39); g.pc = 0x3AAB; return;
            }
            0x5C39 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4171;
                    return;
                }
                g.tick(12);
                g.pc = 0x5C3E;
                if g.should_yield() { return; }
                continue;
            }
            0x5C3E => {
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x5C43); g.pc = 0x372F; return;
            }
            0x5C43 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD087);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5C50;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5C4F;
                if g.should_yield() { return; }
                continue;
            }
            0x5C4F => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.pc = 0x5C50;
                if g.should_yield() { return; }
            }
            0x5C50 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C64;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C54;
                if g.should_yield() { return; }
                continue;
            }
            0x5C54 => {
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5CD2;
                    return;
                }
                g.tick(12);
                g.pc = 0x5C59;
                if g.should_yield() { return; }
                continue;
            }
            0x5C59 => {
                g.tick(16); g.push16(0x5C5C); g.pc = 0x5DF2; return;
            }
            0x5C5C => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(16);
                g.pc = 0x5BBB;
                if g.should_yield() { return; }
                continue;
            }
            0x5C64 => {
                g.tick(16); g.push16(0x5C67); g.pc = 0x5D1F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_5c67(g: &mut Gb) {
    loop {
        match g.pc {
            0x5C67 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.pc = 0x5C6C;
                if g.should_yield() { return; }
            }
            0x5C6C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB3, g.a);
                g.tick(8); g.write8(0xFFB2, g.a);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(16); g.push16(0x5C76); g.pc = 0x01B9; return;
            }
            0x5C76 => {
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C83;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C7C;
                if g.should_yield() { return; }
                continue;
            }
            0x5C7C => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5BBB;
                    return;
                }
                g.tick(12);
                g.pc = 0x5C81;
                if g.should_yield() { return; }
                continue;
            }
            0x5C81 => {
                g.tick(12);
                g.pc = 0x5C6C;
                if g.should_yield() { return; }
                continue;
            }
            0x5C83 => {
                g.tick(16); g.push16(0x5C86); g.pc = 0x3DD8; return;
            }
            0x5C86 => {
                g.tick(16); g.push16(0x5C89); g.pc = 0x16DD; return;
            }
            0x5C89 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD529, g.a);
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x5C93); g.pc = 0x372F; return;
            }
            0x5C93 => {
                g.tick(12); g.a = g.read8(0xD5A1);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5CE4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5C9A;
                if g.should_yield() { return; }
                continue;
            }
            0x5C9A => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x76);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5CE4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5CA2;
                if g.should_yield() { return; }
                continue;
            }
            0x5CA2 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD719, g.a);
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5CAE); g.pc = 0x6042; return;
            }
            0x5CAE => {
                g.tick(16);
                g.pc = 0x5CE4;
                if g.should_yield() { return; }
                continue;
            }
            0x5CB1 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD357, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD354, g.a);
                g.tick(8); g.a = 0x40;
                g.tick(12); g.write8(0xD497, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5CC1 => {
                g.tick(8); g.a = 0x6D;
                g.tick(8); g.alu_cp(0x80);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5CC6;
                if g.should_yield() { return; }
                continue;
            }
            0x5CC6 => {
                g.tick(12); g.set_hl(0x5CCD);
                g.tick(16); g.push16(0x5CCC); g.pc = 0x3C36; return;
            }
            0x5CCC => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5CD2 => {
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5CDA); g.pc = 0x5E85; return;
            }
            0x5CDA => {
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x5CE4); g.pc = 0x372F; return;
            }
            0x5CE4 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB3, g.a);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.write8(0xFFB5, g.a);
                g.tick(12); g.write8(0xD72C, g.a);
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5CF6); g.pc = 0x279C; return;
            }
            0x5CF6 => {
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x5CFB); g.pc = 0x372F; return;
            }
            0x5CFB => {
                g.tick(16); g.push16(0x5CFE); g.pc = 0x5CC1; return;
            }
            0x5CFE => {
                g.tick(12); g.a = g.read8(0xCC47);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5D03;
                if g.should_yield() { return; }
                continue;
            }
            0x5D03 => {
                g.tick(16);
                g.pc = 0x01D7;
                return;
            }
            0x5D1F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xC430);
                g.tick(12); g.set_bc(0x080E);
                g.tick(16); g.push16(0x5D2B); g.pc = 0x16F0; return;
            }
            0x5D2B => {
                g.tick(12); g.set_hl(0xC459);
                g.tick(12); g.set_de(0x5DD2);
                g.tick(16); g.push16(0x5D34); g.pc = 0x1723; return;
            }
            0x5D34 => {
                g.tick(12); g.set_hl(0xC460);
                g.tick(12); g.set_de(0xD157);
                g.tick(16); g.push16(0x5D3D); g.pc = 0x1723; return;
            }
            0x5D3D => {
                g.tick(12); g.set_hl(0xC48D);
                g.tick(16); g.push16(0x5D43); g.pc = 0x5D97; return;
            }
            0x5D43 => {
                g.tick(12); g.set_hl(0xC4B4);
                g.tick(16); g.push16(0x5D49); g.pc = 0x5DAA; return;
            }
            0x5D49 => {
                g.tick(12); g.set_hl(0xC4D9);
                g.tick(16); g.push16(0x5D4F); g.pc = 0x5DBD; return;
            }
            0x5D4F => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.c = 0x1E;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x5D58 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xC3A4);
                g.tick(12); g.set_bc(0x080E);
                g.tick(16); g.push16(0x5D64); g.pc = 0x16F0; return;
            }
            0x5D63 => {
                g.tick(8); g.d = 0xCD;
                g.tick(4); let v_t = g.e; g.alu_and(v_t);
                g.tick(8); g.write8(g.hl(), 0xCD);
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x5D6A;
                if g.should_yield() { return; }
            }
            0x5D64 => {
                g.tick(16); g.push16(0x5D67); g.pc = 0x36A3; return;
            }
            0x5D67 => {
                g.tick(16); g.push16(0x5D6A); g.pc = 0x231C; return;
            }
            0x5D6A => {
                g.tick(12); g.set_hl(0xC3CD);
                g.tick(12); g.set_de(0x5DD2);
                g.tick(16); g.push16(0x5D73); g.pc = 0x1723; return;
            }
            0x5D73 => {
                g.tick(12); g.set_hl(0xC3D4);
                g.tick(12); g.set_de(0xD157);
                g.tick(16); g.push16(0x5D7C); g.pc = 0x1723; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_5d7c(g: &mut Gb) {
    loop {
        match g.pc {
            0x5D7C => {
                g.tick(12); g.set_hl(0xC401);
                g.tick(16); g.push16(0x5D82); g.pc = 0x5D97; return;
            }
            0x5D82 => {
                g.tick(12); g.set_hl(0xC428);
                g.tick(16); g.push16(0x5D88); g.pc = 0x5DAA; return;
            }
            0x5D88 => {
                g.tick(12); g.set_hl(0xC44D);
                g.tick(16); g.push16(0x5D8E); g.pc = 0x5DBD; return;
            }
            0x5D8E => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.c = 0x1E;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x5D97 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD355);
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x5DA0); g.pc = 0x2A81; return;
            }
            0x5DA0 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0xD11D);
                g.tick(12); g.set_bc(0x0102);
                g.tick(16);
                g.pc = 0x3C5B;
                return;
            }
            0x5DAA => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD2F6);
                g.tick(8); g.b = 0x13;
                g.tick(16); g.push16(0x5DB3); g.pc = 0x2A81; return;
            }
            0x5DB3 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0xD11D);
                g.tick(12); g.set_bc(0x0103);
                g.tick(16);
                g.pc = 0x3C5B;
                return;
            }
            0x5DBD => {
                g.tick(12); g.set_de(0xDA40);
                g.tick(12); g.set_bc(0x0103);
                g.tick(16); g.push16(0x5DC6); g.pc = 0x3C5B; return;
            }
            0x5DC6 => {
                g.tick(8); g.write8(g.hl(), 0x6D);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.set_de(0xDA42);
                g.tick(12); g.set_bc(0x8102);
                g.tick(16);
                g.pc = 0x3C5B;
                return;
            }
            0x5DF2 => {
                g.tick(12); g.set_hl(0x5C70);
                g.tick(8); g.b = 0x10;
                g.tick(16); g.push16(0x5DFA); g.pc = 0x3E84; return;
            }
            0x5DFA => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5DFB => {
                g.tick(8); g.a = 0x0A;
                g.tick(12); g.write8(0x0000, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0x6000, g.a);
                g.tick(12); g.write8(0x4000, g.a);
                g.tick(8); g.b = 0x0B;
                g.tick(12); g.set_hl(0xA598);
                g.pc = 0x5E0D;
                if g.should_yield() { return; }
            }
            0x5E0D => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x50);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E1E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E12;
                if g.should_yield() { return; }
                continue;
            }
            0x5E11 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.pc = 0x5E12;
                if g.should_yield() { return; }
            }
            0x5E12 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E0D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E15;
                if g.should_yield() { return; }
                continue;
            }
            0x5E15 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0x0000, g.a);
                g.tick(12); g.write8(0x6000, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E1E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0x0000, g.a);
                g.tick(12); g.write8(0x6000, g.a);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E27 => {
                g.tick(12); g.a = g.read8(0xD357);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD354);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD731);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD497);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_hl(0xD157);
                g.tick(12); g.set_bc(0x0D8A);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x5E41); g.pc = 0x166E; return;
            }
            0x5E41 => {
                g.tick(12); g.set_hl(0xC100);
                g.tick(12); g.set_bc(0x0200);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x5E4B); g.pc = 0x166E; return;
            }
            0x5E4B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD494, g.a);
                g.tick(12); g.write8(0xD495, g.a);
                g.tick(12); g.write8(0xD496, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD497, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD731, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD354, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD357, g.a);
                g.tick(12); g.a = g.read8(0xD089);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x5E6C); g.pc = 0x5CB1; return;
                }
                g.tick(12);
                g.pc = 0x5E6C;
                if g.should_yield() { return; }
                continue;
            }
            0x5E6C => {
                g.tick(12); g.set_hl(0x43F9);
                g.tick(12); g.set_de(0xD157);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x5E78); g.pc = 0x00B1; return;
            }
            0x5E78 => {
                g.tick(12); g.set_hl(0x4400);
                g.tick(12); g.set_de(0xD349);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x5E84); g.pc = 0x00B1; return;
            }
            0x5E84 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E85 => {
                g.tick(16); g.push16(0x5E88); g.pc = 0x2233; return;
            }
            0x5E88 => {
                g.tick(8); g.a = 0x02;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.a = 0xEF;
                g.tick(16); g.push16(0x5E90); g.pc = 0x2211; return;
            }
            0x5E90 => {
                g.tick(16); g.push16(0x5E93); g.pc = 0x16DD; return;
            }
            0x5E93 => {
                g.tick(16); g.push16(0x5E96); g.pc = 0x36A3; return;
            }
            0x5E96 => {
                g.tick(16); g.push16(0x5E99); g.pc = 0x5E27; return;
            }
            0x5E99 => {
                g.tick(8); g.a = 0x18;
                g.tick(16); g.push16(0x5E9E); g.pc = 0x3EB4; return;
            }
            0x5E9E => {
                g.tick(12); g.set_hl(0xD539);
                g.tick(8); g.a = 0x14;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF95, g.a);
                g.tick(16); g.push16(0x5EAE); g.pc = 0x2ACD; return;
            }
            0x5EAD => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.pc = 0x5EAE;
                if g.should_yield() { return; }
            }
            0x5EAE => {
                g.tick(12); g.a = g.read8(0xD07B);
                g.tick(12); g.write8(0xD719, g.a);
                g.tick(16); g.push16(0x5EB7); g.pc = 0x6042; return;
            }
            0x5EB7 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(12); g.a = g.read8(0xD731);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5F2A;
                    return;
                }
                g.tick(12);
                g.pc = 0x5EC2;
                if g.should_yield() { return; }
                continue;
            }
            0x5EC2 => {
                g.tick(12); g.set_de(0x613A);
                g.tick(12); g.set_bc(0x1300);
                g.tick(16); g.push16(0x5ECB); g.pc = 0x6010; return;
            }
            0x5ECB => {
                g.tick(16); g.push16(0x5ECE); g.pc = 0x5FD7; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

