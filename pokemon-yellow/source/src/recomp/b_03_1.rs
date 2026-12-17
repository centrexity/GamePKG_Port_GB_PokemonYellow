// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x03 (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_03_5471(g: &mut Gb) {
    loop {
        match g.pc {
            0x5471 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x54D4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5476;
                if g.should_yield() { return; }
                continue;
            }
            0x5476 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x5477;
                if g.should_yield() { return; }
            }
            0x5477 => {
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(12); g.set_hl(0xCFF3);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(8); g.a = 0xFF;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x548B); g.pc = 0x38A5; return;
            }
            0x548B => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0x03);
                g.tick(8); g.a = 0x0C;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5496;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5494;
                if g.should_yield() { return; }
                continue;
            }
            0x5494 => {
                g.tick(8); g.a = 0x08;
                g.pc = 0x5496;
                if g.should_yield() { return; }
            }
            0x5496 => {
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x549D); g.pc = 0x38B2; return;
            }
            0x549D => {
                g.tick(12); g.set_hl(0xCFE5);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54AF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54AE;
                if g.should_yield() { return; }
                continue;
            }
            0x54AE => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x54AF;
                if g.should_yield() { return; }
            }
            0x54AF => {
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x54B6); g.pc = 0x38B2; return;
            }
            0x54B6 => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54BF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54BB;
                if g.should_yield() { return; }
                continue;
            }
            0x54BB => {
                g.tick(8); g.a = 0xFF;
                g.tick(8); g.write8(0xFF98, g.a);
                g.pc = 0x54BF;
                if g.should_yield() { return; }
            }
            0x54BF => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12); g.a = g.read8(0xD006);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x54D6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54C6;
                if g.should_yield() { return; }
                continue;
            }
            0x54C6 => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54D4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54CB;
                if g.should_yield() { return; }
                continue;
            }
            0x54CB => {
                g.tick(16); g.push16(0x54CE); g.pc = 0x3E6D; return;
            }
            0x54CE => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x54D6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54D4;
                if g.should_yield() { return; }
                continue;
            }
            0x54D4 => {
                g.tick(12);
                g.pc = 0x554E;
                if g.should_yield() { return; }
                continue;
            }
            0x54D6 => {
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(12); g.a = g.read8(0xD006);
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(8); g.a = 0x64;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x54EC); g.pc = 0x38A5; return;
            }
            0x54EC => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.b = 0xFF;
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5501;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54F5;
                if g.should_yield() { return; }
                continue;
            }
            0x54F5 => {
                g.tick(8); g.b = 0xC8;
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5501;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54FB;
                if g.should_yield() { return; }
                continue;
            }
            0x54FB => {
                g.tick(8); g.b = 0x96;
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5501;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5501;
                if g.should_yield() { return; }
                continue;
            }
            0x5501 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x5509); g.pc = 0x38B2; return;
            }
            0x5509 => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.b = 0x63;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x554A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5510;
                if g.should_yield() { return; }
                continue;
            }
            0x5510 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x5518); g.pc = 0x38A5; return;
            }
            0x5518 => {
                g.tick(8); g.a = 0xFF;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x5521); g.pc = 0x38B2; return;
            }
            0x5521 => {
                g.tick(12); g.a = g.read8(0xCFE8);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5534;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5527;
                if g.should_yield() { return; }
                continue;
            }
            0x5527 => {
                g.tick(8); g.alu_and(0x27);
                g.tick(8); g.b = 0x05;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x552F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x552D;
                if g.should_yield() { return; }
                continue;
            }
            0x552D => {
                g.tick(8); g.b = 0x0A;
                g.pc = 0x552F;
                if g.should_yield() { return; }
            }
            0x552F => {
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.write8(0xFF98, g.a);
                g.pc = 0x5534;
                if g.should_yield() { return; }
            }
            0x5534 => {
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(8); g.alu_cp(0x0A);
                g.tick(8); g.b = 0x20;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x554A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x553C;
                if g.should_yield() { return; }
                continue;
            }
            0x553C => {
                g.tick(8); g.alu_cp(0x1E);
                g.tick(8); g.b = 0x61;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x554A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5542;
                if g.should_yield() { return; }
                continue;
            }
            0x5542 => {
                g.tick(8); g.alu_cp(0x46);
                g.tick(8); g.b = 0x62;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x554A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5548;
                if g.should_yield() { return; }
                continue;
            }
            0x5548 => {
                g.tick(8); g.b = 0x63;
                g.pc = 0x554A;
                if g.should_yield() { return; }
            }
            0x554A => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xD11D, g.a);
                g.pc = 0x554E;
                if g.should_yield() { return; }
            }
            0x554E => {
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x5553); g.pc = 0x372F; return;
            }
            0x5553 => {
                g.tick(8); g.a = 0xC1;
                g.tick(12); g.write8(0xD07B, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(12); g.write8(0xD05A, g.a);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x08;
                g.tick(16); g.push16(0x556E); g.pc = 0x3EB4; return;
            }
            0x556E => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.alu_cp(0x10);
                g.tick(12); g.set_hl(0x5697);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5681;
                    return;
                }
                g.tick(12);
                g.pc = 0x5581;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_5581(g: &mut Gb) {
    loop {
        match g.pc {
            0x5581 => {
                g.tick(8); g.alu_cp(0x20);
                g.tick(12); g.set_hl(0x569C);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5681;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5589;
                if g.should_yield() { return; }
                continue;
            }
            0x5589 => {
                g.tick(8); g.alu_cp(0x61);
                g.tick(12); g.set_hl(0x56A1);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5681;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5591;
                if g.should_yield() { return; }
                continue;
            }
            0x5591 => {
                g.tick(8); g.alu_cp(0x62);
                g.tick(12); g.set_hl(0x56A6);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5681;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5599;
                if g.should_yield() { return; }
                continue;
            }
            0x5599 => {
                g.tick(8); g.alu_cp(0x63);
                g.tick(12); g.set_hl(0x56AB);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5681;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x55A1;
                if g.should_yield() { return; }
                continue;
            }
            0x55A1 => {
                g.tick(12); g.set_hl(0xCFE5);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(g.af());
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD068);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(3, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55BA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55B3;
                if g.should_yield() { return; }
                continue;
            }
            0x55B3 => {
                g.tick(8); g.a = 0x4C;
                g.tick(12); g.write8(0xCFD7, g.a);
                g.tick(12);
                g.pc = 0x55C7;
                if g.should_yield() { return; }
                continue;
            }
            0x55BA => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCCEB);
                g.tick(12); g.a = g.read8(0xCFF0);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCFF1);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x55C7;
                if g.should_yield() { return; }
            }
            0x55C7 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCFD7);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.a = g.read8(0xCFF2);
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(12); g.set_hl(0x6C87);
                g.tick(8); g.b = 0x0F;
                g.tick(16); g.push16(0x55DF); g.pc = 0x3E84; return;
            }
            0x55DF => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xCFE4);
                g.tick(12); g.write8(0xD11B, g.a);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x567E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x55FF;
                if g.should_yield() { return; }
                continue;
            }
            0x55FF => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x567E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5603;
                if g.should_yield() { return; }
                continue;
            }
            0x5603 => {
                g.tick(12); g.set_hl(0x56B0);
                g.tick(16); g.push16(0x5609); g.pc = 0x3C36; return;
            }
            0x5609 => {
                g.tick(8); g.a = 0x3A;
                g.tick(16); g.push16(0x560E); g.pc = 0x3EB4; return;
            }
            0x560E => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x02;
                g.tick(12); g.set_hl(0xD2F6);
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x561D); g.pc = 0x3EB4; return;
            }
            0x561D => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x562B); g.pc = 0x3EB4; return;
            }
            0x562B => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5643;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x562F;
                if g.should_yield() { return; }
                continue;
            }
            0x562F => {
                g.tick(12); g.set_hl(0x56C1);
                g.tick(16); g.push16(0x5635); g.pc = 0x3C36; return;
            }
            0x5635 => {
                g.tick(16); g.push16(0x5638); g.pc = 0x0082; return;
            }
            0x5638 => {
                g.tick(12); g.a = g.read8(0xCFE4);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.a = 0x3D;
                g.tick(16); g.push16(0x5643); g.pc = 0x3EB4; return;
            }
            0x5643 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD49B, g.a);
                g.tick(8); g.a = 0x85;
                g.tick(12); g.write8(0xD470, g.a);
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(8); g.alu_cp(0x06);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5666;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5654;
                if g.should_yield() { return; }
                continue;
            }
            0x5654 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(16); g.push16(0x565B); g.pc = 0x0082; return;
            }
            0x565B => {
                g.tick(12); g.set_hl(0x5696);
                g.tick(16); g.push16(0x5661); g.pc = 0x3C36; return;
            }
            0x5661 => {
                g.tick(16); g.push16(0x5664); g.pc = 0x391C; return;
            }
            0x5664 => {
                g.tick(12);
                g.pc = 0x5687;
                if g.should_yield() { return; }
                continue;
            }
            0x5666 => {
                g.tick(16); g.push16(0x5669); g.pc = 0x0082; return;
            }
            0x5669 => {
                g.tick(16); g.push16(0x566C); g.pc = 0x66E8; return;
            }
            0x566C => {
                g.tick(12); g.set_hl(0x56B7);
                g.tick(12); g.a = g.read8(0xD7F0);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5679;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5676;
                if g.should_yield() { return; }
                continue;
            }
            0x5676 => {
                g.tick(12); g.set_hl(0x56BC);
                g.pc = 0x5679;
                if g.should_yield() { return; }
            }
            0x5679 => {
                g.tick(16); g.push16(0x567C); g.pc = 0x3C36; return;
            }
            0x567C => {
                g.tick(12);
                g.pc = 0x5687;
                if g.should_yield() { return; }
                continue;
            }
            0x567E => {
                g.tick(12); g.set_hl(0x56B0);
                g.pc = 0x5681;
                if g.should_yield() { return; }
            }
            0x5681 => {
                g.tick(16); g.push16(0x5684); g.pc = 0x3C36; return;
            }
            0x5684 => {
                g.tick(16); g.push16(0x5687); g.pc = 0x0082; return;
            }
            0x5687 => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x568C;
                if g.should_yield() { return; }
                continue;
            }
            0x568C => {
                g.tick(12); g.set_hl(0xD31C);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCF95, g.a);
                g.tick(16);
                g.pc = 0x2ABD;
                return;
            }
            0x56C8 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x64B5;
                    return;
                }
                g.tick(12);
                g.pc = 0x56CF;
                if g.should_yield() { return; }
                continue;
            }
            0x56CF => {
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x4EB4);
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_56d7(g: &mut Gb) {
    loop {
        match g.pc {
            0x56D7 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x64B5;
                    return;
                }
                g.tick(12);
                g.pc = 0x56DE;
                if g.should_yield() { return; }
                continue;
            }
            0x56DE => {
                g.tick(12); g.a = g.read8(0xD6FF);
                g.tick(12); g.write8(0xD119, g.a);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x64B5;
                    return;
                }
                g.tick(12);
                g.pc = 0x56E9;
                if g.should_yield() { return; }
                continue;
            }
            0x56E9 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5701;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56EC;
                if g.should_yield() { return; }
                continue;
            }
            0x56EC => {
                g.tick(16); g.push16(0x56EF); g.pc = 0x6842; return;
            }
            0x56EF => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD6FF, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD430, g.a);
                g.tick(16); g.push16(0x56FB); g.pc = 0x216B; return;
            }
            0x56FB => {
                g.tick(12); g.set_hl(0x6540);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x5701 => {
                g.tick(16); g.push16(0x5704); g.pc = 0x0805; return;
            }
            0x5704 => {
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x64EB;
                    return;
                }
                g.tick(12);
                g.pc = 0x5707;
                if g.should_yield() { return; }
                continue;
            }
            0x5707 => {
                g.tick(16); g.push16(0x570A); g.pc = 0x6842; return;
            }
            0x570A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD6FF, g.a);
                g.tick(16); g.push16(0x5715); g.pc = 0x216B; return;
            }
            0x5715 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD6FF, g.a);
                g.tick(12); g.set_hl(0x6536);
                g.tick(16); g.push16(0x571F); g.pc = 0x3C36; return;
            }
            0x571F => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD6FF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5725 => {
                g.tick(12); g.a = g.read8(0xD6FF);
                g.tick(12); g.write8(0xD119, g.a);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5754;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x572F;
                if g.should_yield() { return; }
                continue;
            }
            0x572F => {
                g.tick(16); g.push16(0x5732); g.pc = 0x6808; return;
            }
            0x5732 => {
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x64F5;
                    return;
                }
                g.tick(12);
                g.pc = 0x5735;
                if g.should_yield() { return; }
                continue;
            }
            0x5735 => {
                g.tick(12); g.set_hl(0x0AFC);
                g.tick(16); g.push16(0x573B); g.pc = 0x0AA6; return;
            }
            0x573B => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x64F5;
                    return;
                }
                g.tick(12);
                g.pc = 0x573E;
                if g.should_yield() { return; }
                continue;
            }
            0x573E => {
                g.tick(16); g.push16(0x5741); g.pc = 0x579D; return;
            }
            0x5741 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD6FF, g.a);
                g.tick(16); g.push16(0x574E); g.pc = 0x216B; return;
            }
            0x574E => {
                g.tick(12); g.set_hl(0x57C1);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x5754 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.d = 0x10;
                g.tick(16); g.push16(0x575C); g.pc = 0x0985; return;
            }
            0x575C => {
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5774;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5763;
                if g.should_yield() { return; }
                continue;
            }
            0x5763 => {
                g.tick(12); g.set_hl(0x0AFC);
                g.tick(16); g.push16(0x5769); g.pc = 0x0AA6; return;
            }
            0x5769 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5774;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x576B;
                if g.should_yield() { return; }
                continue;
            }
            0x576B => {
                g.tick(12); g.a = g.read8(0xCFC5);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16); g.push16(0x5772); g.pc = 0x15C3; return;
            }
            0x5772 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x577A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5774;
                if g.should_yield() { return; }
                continue;
            }
            0x5774 => {
                g.tick(12); g.set_hl(0x57C6);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x577A => {
                g.tick(16); g.push16(0x577D); g.pc = 0x579D; return;
            }
            0x577D => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD430, g.a);
                g.tick(12); g.set_hl(0xD42F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD6FF, g.a);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(16); g.push16(0x5797); g.pc = 0x216B; return;
            }
            0x5797 => {
                g.tick(16); g.push16(0x579A); g.pc = 0x3DD8; return;
            }
            0x579A => {
                g.tick(16);
                g.pc = 0x0D5E;
                return;
            }
            0x579D => {
                g.tick(12); g.a = g.read8(0xD529);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                g.tick(8); g.b = 0x40;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57B4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57A6;
                if g.should_yield() { return; }
                continue;
            }
            0x57A6 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                g.tick(8); g.b = 0x80;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57B4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57AC;
                if g.should_yield() { return; }
                continue;
            }
            0x57AC => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                g.tick(8); g.b = 0x20;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57B4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57B2;
                if g.should_yield() { return; }
                continue;
            }
            0x57B2 => {
                g.tick(8); g.b = 0x10;
                g.pc = 0x57B4;
                if g.should_yield() { return; }
            }
            0x57B4 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD39, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_57cb(g: &mut Gb) {
    loop {
        match g.pc {
            0x57CB => {
                g.tick(8); g.a = 0x29;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x57D0 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x64B5;
                    return;
                }
                g.tick(12);
                g.pc = 0x57D7;
                if g.should_yield() { return; }
                continue;
            }
            0x57D7 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xD155, g.a);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16); g.push16(0x57EF); g.pc = 0x11C8; return;
            }
            0x57EF => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xCF97, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5857;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57F8;
                if g.should_yield() { return; }
                continue;
            }
            0x57F8 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(16); g.push16(0x57FF); g.pc = 0x585D; return;
            }
            0x57FF => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5854;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5801;
                if g.should_yield() { return; }
                continue;
            }
            0x5801 => {
                g.tick(12); g.set_hl(0x4E18);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x5809); g.pc = 0x3E84; return;
            }
            0x5809 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5830;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x580B;
                if g.should_yield() { return; }
                continue;
            }
            0x580B => {
                g.tick(8); g.e = 0x1B;
                g.tick(12); g.set_hl(0x4000);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x5815); g.pc = 0x3E84; return;
            }
            0x5815 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(16); g.push16(0x581E); g.pc = 0x139A; return;
            }
            0x581E => {
                g.tick(12); g.set_hl(0x58A2);
                g.tick(16); g.push16(0x5824); g.pc = 0x3C36; return;
            }
            0x5824 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD49B, g.a);
                g.tick(8); g.a = 0x82;
                g.tick(12); g.write8(0xD470, g.a);
                g.tick(12);
                g.pc = 0x5857;
                if g.should_yield() { return; }
                continue;
            }
            0x5830 => {
                g.tick(8); g.a = 0x8E;
                g.tick(16); g.push16(0x5835); g.pc = 0x3736; return;
            }
            0x5835 => {
                g.tick(16); g.push16(0x5838); g.pc = 0x373E; return;
            }
            0x5838 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCCD4, g.a);
                g.tick(12); g.set_hl(0x6DB8);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x5845); g.pc = 0x3E84; return;
            }
            0x5845 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0xD31C);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF95, g.a);
                g.tick(16);
                g.pc = 0x2ABD;
                return;
            }
            0x5854 => {
                g.tick(16); g.push16(0x5857); g.pc = 0x64B0; return;
            }
            0x5857 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x585D => {
                g.tick(12); g.set_hl(0x71E5);
                g.tick(12); g.a = g.read8(0xCF97);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_de(0xCD6D);
                g.tick(8); g.a = 0x0E;
                g.tick(12); g.set_bc(0x0002);
                g.tick(16); g.push16(0x5874); g.pc = 0x009D; return;
            }
            0x5874 => {
                g.tick(12); g.set_hl(0xCD6D);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.set_de(0xCD6D);
                g.tick(8); g.a = 0x0E;
                g.tick(12); g.set_bc(0x000D);
                g.tick(16); g.push16(0x5885); g.pc = 0x009D; return;
            }
            0x5885 => {
                g.tick(12); g.set_hl(0xCD6D);
                g.pc = 0x5888;
                if g.should_yield() { return; }
            }
            0x5888 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58A0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x588C;
                if g.should_yield() { return; }
                continue;
            }
            0x588C => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5888;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5892;
                if g.should_yield() { return; }
                continue;
            }
            0x5892 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5888;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x589E;
                if g.should_yield() { return; }
                continue;
            }
            0x589E => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58A0 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58A7 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x64B5;
                    return;
                }
                g.tick(12);
                g.pc = 0x58AE;
                if g.should_yield() { return; }
                continue;
            }
            0x58AE => {
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x64BF;
                    return;
                }
                g.tick(12);
                g.pc = 0x58B5;
                if g.should_yield() { return; }
                continue;
            }
            0x58B5 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(12); g.a = g.read8(0xD151);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58D2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58CD;
                if g.should_yield() { return; }
                continue;
            }
            0x58CD => {
                g.tick(16); g.push16(0x58D0); g.pc = 0x11DD; return;
            }
            0x58D0 => {
                g.tick(12);
                g.pc = 0x58D5;
                if g.should_yield() { return; }
                continue;
            }
            0x58D2 => {
                g.tick(16); g.push16(0x58D5); g.pc = 0x11C8; return;
            }
            0x58D5 => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5BE1;
                    return;
                }
                g.tick(12);
                g.pc = 0x58D8;
                if g.should_yield() { return; }
                continue;
            }
            0x58D8 => {
                g.tick(12); g.set_hl(0xD16A);
                g.tick(12); g.set_bc(0x002C);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x58E4); g.pc = 0x3A74; return;
            }
            0x58E4 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.write8(0xCF06, g.a);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.alu_cp(0x28);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5906;
                    return;
                }
                g.tick(8);
                g.pc = 0x58F8;
                if g.should_yield() { return; }
                continue;
            }
            0x58F8 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0x430A);
                g.tick(8); g.b = 0x3D;
                g.tick(8); g.d = 0x02;
                g.tick(16); g.push16(0x5904); g.pc = 0x3E84; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_5904(g: &mut Gb) {
    loop {
        match g.pc {
            0x5904 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x5906;
                if g.should_yield() { return; }
            }
            0x5906 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.a = g.read8(0xD151);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x591A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5914;
                if g.should_yield() { return; }
                continue;
            }
            0x5914 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58AE;
                    return;
                }
                g.tick(8);
                g.pc = 0x591A;
                if g.should_yield() { return; }
                continue;
            }
            0x591A => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0x35);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x598D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5921;
                if g.should_yield() { return; }
                continue;
            }
            0x5921 => {
                g.tick(8); g.alu_cp(0x34);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x592E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5925;
                if g.should_yield() { return; }
                continue;
            }
            0x5925 => {
                g.tick(8); g.alu_cp(0x23);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5BFA;
                    return;
                }
                g.tick(12);
                g.pc = 0x592A;
                if g.should_yield() { return; }
                continue;
            }
            0x592A => {
                g.tick(8); g.alu_cp(0x10);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x598D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x592E;
                if g.should_yield() { return; }
                continue;
            }
            0x592E => {
                g.tick(12); g.set_bc(0x0004);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.set_bc(0xF008);
                g.tick(8); g.alu_cp(0x0B);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x595B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x593C;
                if g.should_yield() { return; }
                continue;
            }
            0x593C => {
                g.tick(12); g.set_bc(0xF110);
                g.tick(8); g.alu_cp(0x0C);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x595B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5943;
                if g.should_yield() { return; }
                continue;
            }
            0x5943 => {
                g.tick(12); g.set_bc(0xF220);
                g.tick(8); g.alu_cp(0x0D);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x595B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x594A;
                if g.should_yield() { return; }
                continue;
            }
            0x594A => {
                g.tick(12); g.set_bc(0xF307);
                g.tick(8); g.alu_cp(0x0E);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x595B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5951;
                if g.should_yield() { return; }
                continue;
            }
            0x5951 => {
                g.tick(12); g.set_bc(0xF440);
                g.tick(8); g.alu_cp(0x0F);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x595B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5958;
                if g.should_yield() { return; }
                continue;
            }
            0x5958 => {
                g.tick(12); g.set_bc(0xF6FF);
                g.pc = 0x595B;
                if g.should_yield() { return; }
            }
            0x595B => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5B73;
                    return;
                }
                g.tick(12);
                g.pc = 0x5960;
                if g.should_yield() { return; }
                continue;
            }
            0x5960 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5B79;
                    return;
                }
                g.tick(12);
                g.pc = 0x596D;
                if g.should_yield() { return; }
                continue;
            }
            0x596D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD017, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD063);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x001E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_de(0xD022);
                g.tick(12); g.set_bc(0x000A);
                g.tick(16); g.push16(0x5985); g.pc = 0x00B1; return;
            }
            0x5985 => {
                g.tick(8); g.a = 0x28;
                g.tick(16); g.push16(0x598A); g.pc = 0x3EB4; return;
            }
            0x598A => {
                g.tick(16);
                g.pc = 0x5B79;
                return;
            }
            0x598D => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.write8(0xCEEC, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.write8(0xCEEB, g.a);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59F3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x599B;
                if g.should_yield() { return; }
                continue;
            }
            0x599B => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0x35);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59A9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59A2;
                if g.should_yield() { return; }
                continue;
            }
            0x59A2 => {
                g.tick(8); g.alu_cp(0x36);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59A9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59A6;
                if g.should_yield() { return; }
                continue;
            }
            0x59A6 => {
                g.tick(16);
                g.pc = 0x5B73;
                return;
            }
            0x59A9 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCF06);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0x7D6A);
                g.tick(8); g.b = 0x0B;
                g.tick(16); g.push16(0x59BE); g.pc = 0x3E84; return;
            }
            0x59BE => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A00;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59CB;
                if g.should_yield() { return; }
                continue;
            }
            0x59CB => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xCF06);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0xCCF5);
                g.tick(8); g.b = 0x02;
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x59DC); g.pc = 0x3EB4; return;
            }
            0x59DC => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59EE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59E0;
                if g.should_yield() { return; }
                continue;
            }
            0x59E0 => {
                g.tick(12); g.a = g.read8(0xCF06);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0xD057);
                g.tick(8); g.b = 0x01;
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x59EE); g.pc = 0x3EB4; return;
            }
            0x59EE => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x5A00;
                if g.should_yield() { return; }
                continue;
            }
            0x59F3 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0x35);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5B73;
                    return;
                }
                g.tick(12);
                g.pc = 0x59FB;
                if g.should_yield() { return; }
                continue;
            }
            0x59FB => {
                g.tick(8); g.alu_cp(0x36);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5B73;
                    return;
                }
                g.tick(12);
                g.pc = 0x5A00;
                if g.should_yield() { return; }
                continue;
            }
            0x5A00 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_bc(0x0020);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A0D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5A0B;
                if g.should_yield() { return; }
                continue;
            }
            0x5A0B => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                g.pc = 0x5A0D;
                if g.should_yield() { return; }
            }
            0x5A0D => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A2A;
                    return;
                }
                g.tick(8);
                g.pc = 0x5A10;
                if g.should_yield() { return; }
                continue;
            }
            0x5A10 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0x10);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5B73;
                    return;
                }
                g.tick(12);
                g.pc = 0x5A18;
                if g.should_yield() { return; }
                continue;
            }
            0x5A18 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5B73;
                    return;
                }
                g.tick(12);
                g.pc = 0x5A1F;
                if g.should_yield() { return; }
                continue;
            }
            0x5A1F => {
                g.tick(8); g.a = 0x34;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(16);
                g.pc = 0x592E;
                if g.should_yield() { return; }
                continue;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_5a2a(g: &mut Gb) {
    loop {
        match g.pc {
            0x5A2A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD082, g.a);
                g.tick(12); g.write8(0xC02A, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_bc(0x0020);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCEEA, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEE9, g.a);
                g.tick(12); g.a = g.read8(0xD151);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5AC5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5A46;
                if g.should_yield() { return; }
                continue;
            }
            0x5A46 => {
                g.tick(12); g.set_hl(0xCEE9);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_hl(0xD18C);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x5A5D); g.pc = 0x3A74; return;
            }
            0x5A5D => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCEEA, g.a);
                g.tick(8); g.write8(0xFF95, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEE9, g.a);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.b = 0x02;
                g.tick(16); g.push16(0x5A72); g.pc = 0x38B2; return;
            }
            0x5A72 => {
                g.tick(12); g.set_bc(0xFFDF);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEEB, g.a);
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(12); g.write8(0xCEED, g.a);
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEEC, g.a);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xCEEE, g.a);
                g.tick(12); g.set_hl(0xC3B8);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_bc(0x0028);
                g.tick(16); g.push16(0x5A9B); g.pc = 0x3A74; return;
            }
            0x5A9B => {
                g.tick(8); g.a = 0x8D;
                g.tick(16); g.push16(0x5AA0); g.pc = 0x3736; return;
            }
            0x5AA0 => {
                g.tick(8); g.a = g.read8(0xFFFA);
                g.tick(8);
                g.a = g.a | 0x01;
                g.tick(8); g.write8(0xFFFA, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCF93, g.a);
                g.tick(8); g.a = 0x48;
                g.tick(16); g.push16(0x5AB0); g.pc = 0x3EB4; return;
            }
            0x5AB0 => {
                g.tick(8); g.a = g.read8(0xFFFA);
                g.tick(8);
                g.a = g.a & 0xFE;
                g.tick(8); g.write8(0xFFFA, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0xCEEC);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x5AE4;
                if g.should_yield() { return; }
                continue;
            }
            0x5AC5 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0x3D);
                g.tick(8); g.b = 0x3C;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5AE4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5ACE;
                if g.should_yield() { return; }
                continue;
            }
            0x5ACE => {
                g.tick(8); g.b = 0x50;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5AE4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5AD2;
                if g.should_yield() { return; }
                continue;
            }
            0x5AD2 => {
                g.tick(8); g.alu_cp(0x3C);
                g.tick(8); g.b = 0x32;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5AE4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5AD8;
                if g.should_yield() { return; }
                continue;
            }
            0x5AD8 => {
                g.tick(8); g.alu_cp(0x13);
                g.tick(8); g.b = 0xC8;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5AE4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5ADE;
                if g.should_yield() { return; }
                continue;
            }
            0x5ADE => {
                g.tick(8); g.b = 0x32;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5AE4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5AE2;
                if g.should_yield() { return; }
                continue;
            }
            0x5AE2 => {
                g.tick(8); g.b = 0x14;
                g.pc = 0x5AE4;
                if g.should_yield() { return; }
            }
            0x5AE4 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(12); g.write8(0xCEED, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEEE, g.a);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5AF7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5AF2;
                if g.should_yield() { return; }
                continue;
            }
            0x5AF2 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEEE, g.a);
                g.pc = 0x5AF7;
                if g.should_yield() { return; }
            }
            0x5AF7 => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_hl(0x0021);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0x35);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B1D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B06;
                if g.should_yield() { return; }
                continue;
            }
            0x5B06 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5B31;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B10;
                if g.should_yield() { return; }
                continue;
            }
            0x5B10 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0x12);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5B31;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B17;
                if g.should_yield() { return; }
                continue;
            }
            0x5B17 => {
                g.tick(8); g.alu_cp(0x36);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B31;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B1B;
                if g.should_yield() { return; }
                continue;
            }
            0x5B1B => {
                g.tick(12);
                g.pc = 0x5B4A;
                if g.should_yield() { return; }
                continue;
            }
            0x5B1D => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.write8(0xCEEE, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_rr(g.a); g.a = v_r;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.write8(0xCEED, g.a);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(12);
                g.pc = 0x5B3D;
                if g.should_yield() { return; }
                continue;
            }
            0x5B31 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.write8(0xCEEE, g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.write8(0xCEED, g.a);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.pc = 0x5B3D;
                if g.should_yield() { return; }
            }
            0x5B3D => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0x10);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B4A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B44;
                if g.should_yield() { return; }
                continue;
            }
            0x5B44 => {
                g.tick(12); g.set_bc(0xFFE1);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x5B4A;
                if g.should_yield() { return; }
            }
            0x5B4A => {
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B66;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B53;
                if g.should_yield() { return; }
                continue;
            }
            0x5B53 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD014, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(12); g.write8(0xD015, g.a);
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0x10);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B66;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B62;
                if g.should_yield() { return; }
                continue;
            }
            0x5B62 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD017, g.a);
                g.pc = 0x5B66;
                if g.should_yield() { return; }
            }
            0x5B66 => {
                g.tick(12); g.set_hl(0xC390);
                g.tick(12); g.set_bc(0x0028);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x5B6D;
                if g.should_yield() { return; }
            }
            0x5B6D => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B6D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B71;
                if g.should_yield() { return; }
                continue;
            }
            0x5B71 => {
                g.tick(12);
                g.pc = 0x5B79;
                if g.should_yield() { return; }
                continue;
            }
            0x5B73 => {
                g.tick(16); g.push16(0x5B76); g.pc = 0x64B0; return;
            }
            0x5B76 => {
                g.tick(16);
                g.pc = 0x5BE7;
                return;
            }
            0x5B79 => {
                g.tick(12); g.a = g.read8(0xD151);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B84;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B7F;
                if g.should_yield() { return; }
                continue;
            }
            0x5B7F => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x5B83); g.pc = 0x64A5; return;
            }
            0x5B83 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x5B84;
                if g.should_yield() { return; }
            }
            0x5B84 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0x10);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5BC1;
                    return;
                }
                g.tick(8);
                g.pc = 0x5B8B;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_5b8b(g: &mut Gb) {
    loop {
        match g.pc {
            0x5B8B => {
                g.tick(8); g.alu_cp(0x34);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BC1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B8F;
                if g.should_yield() { return; }
                continue;
            }
            0x5B8F => {
                g.tick(8); g.a = 0x8D;
                g.tick(16); g.push16(0x5B94); g.pc = 0x3736; return;
            }
            0x5B94 => {
                g.tick(8); g.a = g.read8(0xFFFA);
                g.tick(8);
                g.a = g.a | 0x01;
                g.tick(8); g.write8(0xFFFA, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCF93, g.a);
                g.tick(8); g.a = 0x48;
                g.tick(16); g.push16(0x5BA4); g.pc = 0x3EB4; return;
            }
            0x5BA4 => {
                g.tick(8); g.a = g.read8(0xFFFA);
                g.tick(8);
                g.a = g.a & 0xFE;
                g.tick(8); g.write8(0xFFFA, g.a);
                g.tick(8); g.a = 0xF7;
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0x35);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BC6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BB6;
                if g.should_yield() { return; }
                continue;
            }
            0x5BB6 => {
                g.tick(8); g.alu_cp(0x36);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BC6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BBA;
                if g.should_yield() { return; }
                continue;
            }
            0x5BBA => {
                g.tick(8); g.a = 0xF5;
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(12);
                g.pc = 0x5BC6;
                if g.should_yield() { return; }
                continue;
            }
            0x5BC1 => {
                g.tick(8); g.a = 0x8E;
                g.tick(16); g.push16(0x5BC6); g.pc = 0x3736; return;
            }
            0x5BC6 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x5BCC); g.pc = 0x16DD; return;
            }
            0x5BCC => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16); g.push16(0x5BD3); g.pc = 0x12D6; return;
            }
            0x5BD3 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x5BDC); g.pc = 0x372F; return;
            }
            0x5BDC => {
                g.tick(16); g.push16(0x5BDF); g.pc = 0x3852; return;
            }
            0x5BDF => {
                g.tick(12);
                g.pc = 0x5BE7;
                if g.should_yield() { return; }
                continue;
            }
            0x5BE1 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x5BE7;
                if g.should_yield() { return; }
            }
            0x5BE7 => {
                g.tick(12); g.a = g.read8(0xD151);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5BEC;
                if g.should_yield() { return; }
                continue;
            }
            0x5BEC => {
                g.tick(16); g.push16(0x5BEF); g.pc = 0x3DF2; return;
            }
            0x5BEF => {
                if g.flag_z() {
                    g.tick(16); g.push16(0x5BF2); g.pc = 0x3E03; return;
                }
                g.tick(12);
                g.pc = 0x5BF2;
                if g.should_yield() { return; }
                continue;
            }
            0x5BF2 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5BF7;
                if g.should_yield() { return; }
                continue;
            }
            0x5BF7 => {
                g.tick(16);
                g.pc = 0x2F66;
                return;
            }
            0x5BFA => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.set_bc(0x0021);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(16); g.push16(0x5C0D); g.pc = 0x132F; return;
            }
            0x5C0D => {
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(16); g.push16(0x5C15); g.pc = 0x139A; return;
            }
            0x5C15 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0x28);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5C83;
                    return;
                }
                g.tick(12);
                g.pc = 0x5C1F;
                if g.should_yield() { return; }
                continue;
            }
            0x5C1F => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.alu_sub(0x23);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(12); g.set_bc(0x0011);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5C2C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C2B;
                if g.should_yield() { return; }
                continue;
            }
            0x5C2B => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x5C2C;
                if g.should_yield() { return; }
            }
            0x5C2C => {
                g.tick(8); g.a = 0x0A;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x64);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5C6A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C34;
                if g.should_yield() { return; }
                continue;
            }
            0x5C34 => {
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5C39;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C37;
                if g.should_yield() { return; }
                continue;
            }
            0x5C37 => {
                g.tick(8); g.a = 0xFF;
                g.pc = 0x5C39;
                if g.should_yield() { return; }
            }
            0x5C39 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x5C3E); g.pc = 0x5C74; return;
            }
            0x5C3E => {
                g.tick(12); g.set_hl(0x5D4E);
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_sub(0x22);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x5C47;
                if g.should_yield() { return; }
            }
            0x5C47 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C53;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C4A;
                if g.should_yield() { return; }
                continue;
            }
            0x5C4A => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0x50;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C4A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C51;
                if g.should_yield() { return; }
                continue;
            }
            0x5C51 => {
                g.tick(12);
                g.pc = 0x5C47;
                if g.should_yield() { return; }
                continue;
            }
            0x5C53 => {
                g.tick(12); g.set_de(0xCF4A);
                g.tick(12); g.set_bc(0x000A);
                g.tick(16); g.push16(0x5C5C); g.pc = 0x00B1; return;
            }
            0x5C5C => {
                g.tick(8); g.a = 0x8E;
                g.tick(16); g.push16(0x5C61); g.pc = 0x2238; return;
            }
            0x5C61 => {
                g.tick(12); g.set_hl(0x5D44);
                g.tick(16); g.push16(0x5C67); g.pc = 0x3C36; return;
            }
            0x5C67 => {
                g.tick(16);
                g.pc = 0x64A5;
                return;
            }
            0x5C6A => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_hl(0x5D49);
                g.tick(16); g.push16(0x5C71); g.pc = 0x3C36; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_5c71(g: &mut Gb) {
    loop {
        match g.pc {
            0x5C71 => {
                g.tick(16);
                g.pc = 0x3DF2;
                return;
            }
            0x5C74 => {
                g.tick(12); g.set_bc(0x0022);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_bc(0xFFEE);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.b = 0x01;
                g.tick(16);
                g.pc = 0x392B;
                return;
            }
            0x5C83 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x0021);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x64);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C6A;
                    return;
                }
                g.tick(8);
                g.pc = 0x5C8D;
                if g.should_yield() { return; }
                continue;
            }
            0x5C8D => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_hl(0x4DC0);
                g.tick(8); g.b = 0x16;
                g.tick(16); g.push16(0x5C9D); g.pc = 0x3E84; return;
            }
            0x5C9D => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0xFFED);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x0022);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x5CC4); g.pc = 0x5C74; return;
            }
            0x5CC4 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0023);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_de(0xFFE0);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xF8;
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(16); g.push16(0x5CE2); g.pc = 0x12D6; return;
            }
            0x5CE2 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(16); g.push16(0x5CF2); g.pc = 0x1132; return;
            }
            0x5CF2 => {
                g.tick(8); g.d = 0x01;
                g.tick(12); g.set_hl(0x568A);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x5CFC); g.pc = 0x3E84; return;
            }
            0x5CFC => {
                g.tick(16); g.push16(0x5CFF); g.pc = 0x3852; return;
            }
            0x5CFF => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(8); g.a = 0x1A;
                g.tick(16); g.push16(0x5D08); g.pc = 0x3EB4; return;
            }
            0x5D08 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCCD4, g.a);
                g.tick(12); g.set_hl(0x430A);
                g.tick(8); g.b = 0x3D;
                g.tick(8); g.d = 0x01;
                g.tick(16); g.push16(0x5D16); g.pc = 0x3E84; return;
            }
            0x5D16 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCF06);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0x7D6A);
                g.tick(8); g.b = 0x0B;
                g.tick(16); g.push16(0x5D28); g.pc = 0x3E84; return;
            }
            0x5D28 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0x6DB8);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x5D34); g.pc = 0x3E84; return;
            }
            0x5D34 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(16);
                g.pc = 0x64A5;
                return;
            }
            0x5D72 => {
                g.tick(12); g.set_hl(0x5DC5);
                g.tick(16); g.push16(0x5D78); g.pc = 0x3C36; return;
            }
            0x5D78 => {
                g.tick(12); g.set_hl(0xD006);
                g.tick(8);
                let v_t = g.read8(g.hl()); let v_r = g.cb_srl(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.a = 0xCA;
                g.tick(12); g.set_hl(0xCCE9);
                g.tick(12); g.set_de(0xCCE8);
                g.tick(12);
                g.pc = 0x5D9F;
                if g.should_yield() { return; }
                continue;
            }
            0x5D87 => {
                g.tick(12); g.set_hl(0x5DCA);
                g.tick(16); g.push16(0x5D8D); g.pc = 0x3C36; return;
            }
            0x5D8D => {
                g.tick(12); g.set_hl(0xD006);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5D96;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D94;
                if g.should_yield() { return; }
                continue;
            }
            0x5D94 => {
                g.tick(8); g.a = 0xFF;
                g.pc = 0x5D96;
                if g.should_yield() { return; }
            }
            0x5D96 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xC9;
                g.tick(12); g.set_hl(0xCCE8);
                g.tick(12); g.set_de(0xCCE9);
                g.pc = 0x5D9F;
                if g.should_yield() { return; }
            }
            0x5D9F => {
                g.tick(12); g.write8(0xD07B, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(4); g.write8(g.de(), g.a);
                g.pc = 0x5DA9;
                if g.should_yield() { return; }
            }
            0x5DA9 => {
                g.tick(16); g.push16(0x5DAC); g.pc = 0x3E6D; return;
            }
            0x5DAC => {
                g.tick(8); g.alu_and(0x07);
                g.tick(8); g.alu_cp(0x05);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5DA9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5DB2;
                if g.should_yield() { return; }
                continue;
            }
            0x5DB2 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5DBA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5DB8;
                if g.should_yield() { return; }
                continue;
            }
            0x5DB8 => {
                g.tick(8); g.a = 0xFF;
                g.pc = 0x5DBA;
                if g.should_yield() { return; }
            }
            0x5DBA => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x08;
                g.tick(16); g.push16(0x5DC0); g.pc = 0x3EB4; return;
            }
            0x5DC0 => {
                g.tick(8); g.c = 0x46;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x5DCF => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E25;
                    return;
                }
                g.tick(8);
                g.pc = 0x5DD5;
                if g.should_yield() { return; }
                continue;
            }
            0x5DD5 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0xF7);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E25;
                    return;
                }
                g.tick(8);
                g.pc = 0x5DDC;
                if g.should_yield() { return; }
                continue;
            }
            0x5DDC => {
                g.tick(8); g.alu_cp(0x58);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E25;
                    return;
                }
                g.tick(8);
                g.pc = 0x5DE0;
                if g.should_yield() { return; }
                continue;
            }
            0x5DE0 => {
                g.tick(8); g.alu_cp(0x5A);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E25;
                    return;
                }
                g.tick(8);
                g.pc = 0x5DE4;
                if g.should_yield() { return; }
                continue;
            }
            0x5DE4 => {
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0x5E28);
                g.pc = 0x5DEB;
                if g.should_yield() { return; }
            }
            0x5DEB => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E25;
                    return;
                }
                g.tick(8);
                g.pc = 0x5DF0;
                if g.should_yield() { return; }
                continue;
            }
            0x5DF0 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5DEB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5DF3;
                if g.should_yield() { return; }
                continue;
            }
            0x5DF3 => {
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5DFD); g.pc = 0x1510; return;
            }
            0x5DFD => {
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xEF; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD78F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xDA46, g.a);
                g.tick(12); g.write8(0xD61E, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD077, g.a);
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(12); g.a = g.read8(0xD151);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5E1A;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

