// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x0F (part 6).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_0f_7027(g: &mut Gb) {
    loop {
        match g.pc {
            0x7027 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x3E6D;
                    return;
                }
                g.tick(12);
                g.pc = 0x702F;
                if g.should_yield() { return; }
                continue;
            }
            0x702F => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xCCDE);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xD147);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCCDE, g.a);
                g.tick(8); g.alu_cp(0x09);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7045;
                if g.should_yield() { return; }
                continue;
            }
            0x7045 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCCDE, g.a);
                g.tick(12); g.set_hl(0xD147);
                g.tick(8); g.b = 0x09;
                g.pc = 0x7051;
                if g.should_yield() { return; }
            }
            0x7051 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7051;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x705B;
                if g.should_yield() { return; }
                continue;
            }
            0x705B => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x705F => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0xCFE9);
                g.tick(12); g.set_de(0xD066);
                g.tick(12); g.a = g.read8(0xCFD1);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7076;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x706D;
                if g.should_yield() { return; }
                continue;
            }
            0x706D => {
                g.tick(12); g.set_hl(0xD018);
                g.tick(12); g.set_de(0xD066);
                g.tick(12); g.a = g.read8(0xCFCB);
                g.pc = 0x7076;
                if g.should_yield() { return; }
            }
            0x7076 => {
                g.tick(8); g.alu_cp(0x78);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x707D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x707A;
                if g.should_yield() { return; }
                continue;
            }
            0x707A => {
                g.tick(8); g.alu_cp(0x99);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x707D;
                if g.should_yield() { return; }
                continue;
            }
            0x707D => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7081;
                if g.should_yield() { return; }
                continue;
            }
            0x7081 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x08);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7085;
                if g.should_yield() { return; }
                continue;
            }
            0x7085 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x08);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7089;
                if g.should_yield() { return; }
                continue;
            }
            0x7089 => {
                g.tick(12); g.a = g.read8(0xD05E);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x708E;
                if g.should_yield() { return; }
                continue;
            }
            0x708E => {
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xCC5B, g.a);
                g.pc = 0x7093;
                if g.should_yield() { return; }
            }
            0x7093 => {
                g.tick(12); g.write8(0xD07B, g.a);
                g.tick(16); g.push16(0x7099); g.pc = 0x3DDB; return;
            }
            0x7099 => {
                g.tick(8); g.a = 0x08;
                g.tick(16); g.push16(0x709E); g.pc = 0x3EB4; return;
            }
            0x709E => {
                g.tick(12); g.set_hl(0x4E98);
                g.tick(8); g.b = 0x1E;
                g.tick(16); g.push16(0x70A6); g.pc = 0x3E84; return;
            }
            0x70A6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x70A7 => {
                g.tick(16); g.push16(0x70AA); g.pc = 0x70AD; return;
            }
            0x70AA => {
                g.tick(8); g.b = 0x01;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x70AD => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.a = g.read8(0xCFD2);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x70B8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x70B5;
                if g.should_yield() { return; }
                continue;
            }
            0x70B5 => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.pc = 0x70B8;
                if g.should_yield() { return; }
            }
            0x70B8 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(12); g.set_hl(0x70C5);
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); g.pc = g.hl(); return;
            }
            0x7171 => {
                g.tick(12); g.set_de(0xCFE8);
                g.tick(12); g.set_bc(0xD067);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x7183;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x717D;
                if g.should_yield() { return; }
                continue;
            }
            0x717D => {
                g.tick(12); g.set_de(0xD017);
                g.tick(12); g.set_bc(0xD062);
                g.pc = 0x7183;
                if g.should_yield() { return; }
            }
            0x7183 => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                g.tick(8);
                g.a = g.a & 0xDF;
                g.tick(4); g.write8(g.bc(), g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x71A6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x718B;
                if g.should_yield() { return; }
                continue;
            }
            0x718B => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_and(0x07);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7197;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7191;
                if g.should_yield() { return; }
                continue;
            }
            0x7191 => {
                g.tick(12); g.set_hl(0x71CD);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x7197 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x71C5;
                    return;
                }
                g.tick(8);
                g.pc = 0x719B;
                if g.should_yield() { return; }
                continue;
            }
            0x719B => {
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x719F); g.pc = 0x66F1; return;
            }
            0x719F => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.a = g.read8(0xD05E);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x71C5;
                    return;
                }
                g.tick(8);
                g.pc = 0x71A6;
                if g.should_yield() { return; }
                continue;
            }
            0x71A6 => {
                g.tick(16); g.push16(0x71A9); g.pc = 0x7027; return;
            }
            0x71A9 => {
                g.tick(8); g.alu_and(0x07);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x71A6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x71AD;
                if g.should_yield() { return; }
                continue;
            }
            0x71AD => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD498);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x71BA;
                    return;
                }
                g.tick(8);
                g.pc = 0x71B4;
                if g.should_yield() { return; }
                continue;
            }
            0x71B4 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_and(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x71A6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x71B9;
                if g.should_yield() { return; }
                continue;
            }
            0x71B9 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x71BA;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_71ba(g: &mut Gb) {
    loop {
        match g.pc {
            0x71BA => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(16); g.push16(0x71BF); g.pc = 0x7B64; return;
            }
            0x71BF => {
                g.tick(12); g.set_hl(0x71C8);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x71C5 => {
                g.tick(16);
                g.pc = 0x7B39;
                return;
            }
            0x71D2 => {
                g.tick(12); g.set_hl(0xCFE8);
                g.tick(12); g.set_de(0xCFD2);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x71E3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x71DD;
                if g.should_yield() { return; }
                continue;
            }
            0x71DD => {
                g.tick(12); g.set_hl(0xD017);
                g.tick(12); g.set_de(0xCFCC);
                g.pc = 0x71E3;
                if g.should_yield() { return; }
            }
            0x71E3 => {
                g.tick(16); g.push16(0x71E6); g.pc = 0x7B54; return;
            }
            0x71E6 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7256;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x71E8;
                if g.should_yield() { return; }
                continue;
            }
            0x71E8 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7256;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x71ED;
                if g.should_yield() { return; }
                continue;
            }
            0x71ED => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7256;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x71F2;
                if g.should_yield() { return; }
                continue;
            }
            0x71F2 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7256;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x71F7;
                if g.should_yield() { return; }
                continue;
            }
            0x71F7 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x02);
                g.tick(8); g.b = 0x34;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7213;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x71FE;
                if g.should_yield() { return; }
                continue;
            }
            0x71FE => {
                g.tick(8); g.alu_cp(0x21);
                g.tick(8); g.b = 0x67;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7213;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7204;
                if g.should_yield() { return; }
                continue;
            }
            0x7204 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x7209); g.pc = 0x66F1; return;
            }
            0x7209 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xD05E);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x725A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7211;
                if g.should_yield() { return; }
                continue;
            }
            0x7211 => {
                g.tick(12);
                g.pc = 0x7218;
                if g.should_yield() { return; }
                continue;
            }
            0x7213 => {
                g.tick(16); g.push16(0x7216); g.pc = 0x7027; return;
            }
            0x7216 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7218;
                if g.should_yield() { return; }
                continue;
            }
            0x7218 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(8); g.push16(g.de());
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.b = 0xC7;
                g.tick(12); g.set_hl(0xD063);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(12); g.set_de(0xD06B);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7233;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x722B;
                if g.should_yield() { return; }
                continue;
            }
            0x722B => {
                g.tick(8); g.b = 0xA9;
                g.tick(12); g.set_hl(0xD068);
                g.tick(12); g.set_de(0xD070);
                g.pc = 0x7233;
                if g.should_yield() { return; }
            }
            0x7233 => {
                g.tick(8); g.alu_cp(0x5C);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7240;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7237;
                if g.should_yield() { return; }
                continue;
            }
            0x7237 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.set_hl(0x7267);
                g.tick(12);
                g.pc = 0x7243;
                if g.should_yield() { return; }
                continue;
            }
            0x7240 => {
                g.tick(12); g.set_hl(0x7262);
                g.pc = 0x7243;
                if g.should_yield() { return; }
            }
            0x7243 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x42);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7250;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7249;
                if g.should_yield() { return; }
                continue;
            }
            0x7249 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x724D); g.pc = 0x7B71; return;
            }
            0x724D => {
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x7250 => {
                g.tick(16); g.push16(0x7253); g.pc = 0x7B64; return;
            }
            0x7253 => {
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x7256 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x42);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x725A;
                if g.should_yield() { return; }
                continue;
            }
            0x725A => {
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x725F); g.pc = 0x372F; return;
            }
            0x725F => {
                g.tick(16);
                g.pc = 0x7B39;
                return;
            }
            0x726C => {
                g.tick(12); g.set_hl(0x76E7);
                g.tick(8); g.b = 0x01;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x7274 => {
                g.tick(12); g.set_hl(0xD014);
                g.tick(12); g.set_de(0xD062);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7285;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x727F;
                if g.should_yield() { return; }
                continue;
            }
            0x727F => {
                g.tick(12); g.set_hl(0xCFE5);
                g.tick(12); g.set_de(0xD067);
                g.pc = 0x7285;
                if g.should_yield() { return; }
            }
            0x7285 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8);
                g.a = g.a & 0x7F;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x728F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(16); g.push16(0x7296); g.pc = 0x7B54; return;
            }
            0x7296 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7297;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_7297(g: &mut Gb) {
    loop {
        match g.pc {
            0x7297 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x7317;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x729D;
                if g.should_yield() { return; }
                continue;
            }
            0x729D => {
                g.tick(12); g.a = g.read8(0xCFE8);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x7398;
                    return;
                }
                g.tick(12);
                g.pc = 0x72A4;
                if g.should_yield() { return; }
                continue;
            }
            0x72A4 => {
                g.tick(12); g.a = g.read8(0xCFD4);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCFE9);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x72AD;
                if g.should_yield() { return; }
                continue;
            }
            0x72AD => {
                g.tick(12); g.a = g.read8(0xCFEA);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x72B2;
                if g.should_yield() { return; }
                continue;
            }
            0x72B2 => {
                g.tick(12); g.a = g.read8(0xCFD2);
                g.tick(8); g.alu_cp(0x23);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x72C7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x72B9;
                if g.should_yield() { return; }
                continue;
            }
            0x72B9 => {
                g.tick(12); g.a = g.read8(0xD498);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = 0x05;
                g.tick(8); g.b = 0x4D;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x72D1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x72C3;
                if g.should_yield() { return; }
                continue;
            }
            0x72C3 => {
                g.tick(8); g.b = 0x1A;
                g.tick(12);
                g.pc = 0x72D1;
                if g.should_yield() { return; }
                continue;
            }
            0x72C7 => {
                g.tick(8); g.alu_cp(0x07);
                g.tick(8); g.b = 0x1A;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x72D1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x72CD;
                if g.should_yield() { return; }
                continue;
            }
            0x72CD => {
                g.tick(8); g.b = 0x4D;
                g.tick(8); g.alu_sub(0x1E);
                g.pc = 0x72D1;
                if g.should_yield() { return; }
            }
            0x72D1 => {
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x72D5); g.pc = 0x7027; return;
            }
            0x72D5 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x72D8;
                if g.should_yield() { return; }
                continue;
            }
            0x72D8 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x72F1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x72DD;
                if g.should_yield() { return; }
                continue;
            }
            0x72DD => {
                g.tick(8); g.alu_cp(0x05);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7304;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x72E1;
                if g.should_yield() { return; }
                continue;
            }
            0x72E1 => {
                g.tick(8); g.a = 0x40;
                g.tick(12); g.write8(0xCFE8, g.a);
                g.tick(16); g.push16(0x72E9); g.pc = 0x6EB3; return;
            }
            0x72E9 => {
                g.tick(8); g.a = 0xA9;
                g.tick(16); g.push16(0x72EE); g.pc = 0x7B94; return;
            }
            0x72EE => {
                g.tick(16);
                g.pc = 0x7B49;
                return;
            }
            0x72F1 => {
                g.tick(8); g.a = 0x10;
                g.tick(12); g.write8(0xCFE8, g.a);
                g.tick(16); g.push16(0x72F9); g.pc = 0x6EF0; return;
            }
            0x72F9 => {
                g.tick(8); g.a = 0xA9;
                g.tick(16); g.push16(0x72FE); g.pc = 0x7B94; return;
            }
            0x72FE => {
                g.tick(12); g.set_hl(0x738E);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x7304 => {
                g.tick(16); g.push16(0x7307); g.pc = 0x79AA; return;
            }
            0x7307 => {
                g.tick(8); g.a = 0x20;
                g.tick(12); g.write8(0xCFE8, g.a);
                g.tick(8); g.a = 0xA9;
                g.tick(16); g.push16(0x7311); g.pc = 0x7B94; return;
            }
            0x7311 => {
                g.tick(12); g.set_hl(0x7393);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x7317 => {
                g.tick(12); g.a = g.read8(0xD017);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x7398;
                    return;
                }
                g.tick(12);
                g.pc = 0x731E;
                if g.should_yield() { return; }
                continue;
            }
            0x731E => {
                g.tick(12); g.a = g.read8(0xCFCE);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD018);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7327;
                if g.should_yield() { return; }
                continue;
            }
            0x7327 => {
                g.tick(12); g.a = g.read8(0xD019);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x732C;
                if g.should_yield() { return; }
                continue;
            }
            0x732C => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.tick(8); g.alu_cp(0x23);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7341;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7333;
                if g.should_yield() { return; }
                continue;
            }
            0x7333 => {
                g.tick(12); g.a = g.read8(0xD498);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = 0x05;
                g.tick(8); g.b = 0x4D;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x734B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x733D;
                if g.should_yield() { return; }
                continue;
            }
            0x733D => {
                g.tick(8); g.b = 0x1A;
                g.tick(12);
                g.pc = 0x734B;
                if g.should_yield() { return; }
                continue;
            }
            0x7341 => {
                g.tick(8); g.alu_cp(0x07);
                g.tick(8); g.b = 0x1A;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x734B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7347;
                if g.should_yield() { return; }
                continue;
            }
            0x7347 => {
                g.tick(8); g.b = 0x4D;
                g.tick(8); g.alu_sub(0x1E);
                g.pc = 0x734B;
                if g.should_yield() { return; }
            }
            0x734B => {
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x734F); g.pc = 0x7027; return;
            }
            0x734F => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7352;
                if g.should_yield() { return; }
                continue;
            }
            0x7352 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x736B;
                    return;
                }
                g.tick(8);
                g.pc = 0x7357;
                if g.should_yield() { return; }
                continue;
            }
            0x7357 => {
                g.tick(8); g.alu_cp(0x05);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x737E;
                    return;
                }
                g.tick(8);
                g.pc = 0x735B;
                if g.should_yield() { return; }
                continue;
            }
            0x735B => {
                g.tick(8); g.a = 0x40;
                g.tick(12); g.write8(0xD017, g.a);
                g.tick(16); g.push16(0x7363); g.pc = 0x6EB3; return;
            }
            0x7363 => {
                g.tick(8); g.a = 0xC7;
                g.tick(16); g.push16(0x7368); g.pc = 0x7B71; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_7368(g: &mut Gb) {
    loop {
        match g.pc {
            0x7368 => {
                g.tick(16);
                g.pc = 0x7B49;
                return;
            }
            0x736B => {
                g.tick(8); g.a = 0x10;
                g.tick(12); g.write8(0xD017, g.a);
                g.tick(16); g.push16(0x7373); g.pc = 0x6EF0; return;
            }
            0x7373 => {
                g.tick(8); g.a = 0xC7;
                g.tick(16); g.push16(0x7378); g.pc = 0x7B71; return;
            }
            0x7378 => {
                g.tick(12); g.set_hl(0x738E);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x737E => {
                g.tick(8); g.a = 0x20;
                g.tick(12); g.write8(0xD017, g.a);
                g.tick(8); g.a = 0xC7;
                g.tick(16); g.push16(0x7388); g.pc = 0x7B71; return;
            }
            0x7388 => {
                g.tick(12); g.set_hl(0x7393);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x7398 => {
                g.tick(8); g.alu_and(0x20);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x739B;
                if g.should_yield() { return; }
                continue;
            }
            0x739B => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x73BC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x73A0;
                if g.should_yield() { return; }
                continue;
            }
            0x73A0 => {
                g.tick(12); g.a = g.read8(0xCFD4);
                g.tick(8); g.alu_sub(0x14);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x73A6;
                if g.should_yield() { return; }
                continue;
            }
            0x73A6 => {
                g.tick(12); g.write8(0xCFE8, g.a);
                g.tick(12); g.set_hl(0xD8A7);
                g.tick(12); g.a = g.read8(0xCFE7);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x73B5); g.pc = 0x3A74; return;
            }
            0x73B5 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x73D9);
                g.tick(12);
                g.pc = 0x73D6;
                if g.should_yield() { return; }
                continue;
            }
            0x73BC => {
                g.tick(12); g.a = g.read8(0xCFCE);
                g.tick(8); g.alu_sub(0x14);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x73C2;
                if g.should_yield() { return; }
                continue;
            }
            0x73C2 => {
                g.tick(12); g.write8(0xD017, g.a);
                g.tick(12); g.set_hl(0xD16E);
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x73D1); g.pc = 0x3A74; return;
            }
            0x73D1 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x73D9);
                g.pc = 0x73D6;
                if g.should_yield() { return; }
            }
            0x73D6 => {
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x73DE => {
                g.tick(12); g.set_hl(0xCD1A);
                g.tick(12); g.set_de(0xCFD2);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x73EF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x73E9;
                if g.should_yield() { return; }
                continue;
            }
            0x73E9 => {
                g.tick(12); g.set_hl(0xCD2E);
                g.tick(12); g.set_de(0xCFCC);
                g.pc = 0x73EF;
                if g.should_yield() { return; }
            }
            0x73EF => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_sub(0x0A);
                g.tick(8); g.alu_cp(0x08);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x73F8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x73F6;
                if g.should_yield() { return; }
                continue;
            }
            0x73F6 => {
                g.tick(8); g.alu_sub(0x28);
                g.pc = 0x73F8;
                if g.should_yield() { return; }
            }
            0x73F8 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.a = 0x0D;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x74D8;
                    return;
                }
                g.tick(12);
                g.pc = 0x7404;
                if g.should_yield() { return; }
                continue;
            }
            0x7404 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x12);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7410;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7409;
                if g.should_yield() { return; }
                continue;
            }
            0x7409 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.a = 0x0D;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7410;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x740F;
                if g.should_yield() { return; }
                continue;
            }
            0x740F => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x7410;
                if g.should_yield() { return; }
            }
            0x7410 => {
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7480;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7416;
                if g.should_yield() { return; }
                continue;
            }
            0x7416 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD025);
                g.tick(12); g.set_de(0xCD12);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7428;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7422;
                if g.should_yield() { return; }
                continue;
            }
            0x7422 => {
                g.tick(12); g.set_hl(0xCFF6);
                g.tick(12); g.set_de(0xCD26);
                g.pc = 0x7428;
                if g.should_yield() { return; }
            }
            0x7428 => {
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
                    g.pc = 0x7434;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7433;
                if g.should_yield() { return; }
                continue;
            }
            0x7433 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x7434;
                if g.should_yield() { return; }
            }
            0x7434 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.alu_sub(0xE7);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7440;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x743A;
                if g.should_yield() { return; }
                continue;
            }
            0x743A => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_sbc(0x03);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x74D6;
                    return;
                }
                g.tick(12);
                g.pc = 0x7440;
                if g.should_yield() { return; }
                continue;
            }
            0x7440 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0x7681);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_sla(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x745D); g.pc = 0x38A5; return;
            }
            0x745D => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x7465); g.pc = 0x38B2; return;
            }
            0x7465 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(8); g.alu_sub(0xE7);
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(8); g.alu_sbc(0x03);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x7479;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x7471;
                if g.should_yield() { return; }
                continue;
            }
            0x7471 => {
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(8); g.a = 0xE7;
                g.tick(8); g.write8(0xFF98, g.a);
                g.pc = 0x7479;
                if g.should_yield() { return; }
            }
            0x7479 => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x7480;
                if g.should_yield() { return; }
            }
            0x7480 => {
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(16); g.push16(0x7485); g.pc = 0x763E; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_7485(g: &mut Gb) {
    loop {
        match g.pc {
            0x7485 => {
                g.tick(12); g.set_hl(0xD062);
                g.tick(12); g.set_de(0xCFD1);
                g.tick(12); g.set_bc(0xCCF7);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x749C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7493;
                if g.should_yield() { return; }
                continue;
            }
            0x7493 => {
                g.tick(12); g.set_hl(0xD067);
                g.tick(12); g.set_de(0xCFCB);
                g.tick(12); g.set_bc(0xCCF3);
                g.pc = 0x749C;
                if g.should_yield() { return; }
            }
            0x749C => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x6B);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x74AF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x74A1;
                if g.should_yield() { return; }
                continue;
            }
            0x74A1 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(4, v_t);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0x5816);
                g.tick(8); g.b = 0x1E;
                if !g.flag_z() {
                    g.tick(16); g.push16(0x74AE); g.pc = 0x3E84; return;
                }
                g.tick(12);
                g.pc = 0x74AE;
                if g.should_yield() { return; }
                continue;
            }
            0x74AE => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.pc = 0x74AF;
                if g.should_yield() { return; }
            }
            0x74AF => {
                g.tick(16); g.push16(0x74B2); g.pc = 0x7B83; return;
            }
            0x74B2 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x6B);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x74C4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x74B7;
                if g.should_yield() { return; }
                continue;
            }
            0x74B7 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = 0x01;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(12); g.set_hl(0x58B2);
                g.tick(8); g.b = 0x1E;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x74C4); g.pc = 0x3E84; return;
                }
                g.tick(12);
                g.pc = 0x74C4;
                if g.should_yield() { return; }
                continue;
            }
            0x74C4 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x74CA); g.pc = 0x6FA5; return;
                }
                g.tick(12);
                g.pc = 0x74CA;
                if g.should_yield() { return; }
                continue;
            }
            0x74CA => {
                g.tick(12); g.set_hl(0x74DE);
                g.tick(16); g.push16(0x74D0); g.pc = 0x3C36; return;
            }
            0x74D0 => {
                g.tick(16); g.push16(0x74D3); g.pc = 0x6EB3; return;
            }
            0x74D3 => {
                g.tick(16);
                g.pc = 0x6EF0;
                return;
            }
            0x74D6 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.pc = 0x74D8;
                if g.should_yield() { return; }
            }
            0x74D8 => {
                g.tick(12); g.set_hl(0x7B19);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x74E3 => {
                g.tick(12); g.set_hl(0x74F8);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.a = g.read8(0xCFD2);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x74F1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x74EE;
                if g.should_yield() { return; }
                continue;
            }
            0x74EE => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.pc = 0x74F1;
                if g.should_yield() { return; }
            }
            0x74F1 => {
                g.tick(8); g.alu_cp(0x12);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x74F4;
                if g.should_yield() { return; }
                continue;
            }
            0x74F4 => {
                g.tick(12); g.set_hl(0x74FD);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7502 => {
                g.tick(12); g.set_hl(0xCD2E);
                g.tick(12); g.set_de(0xCFD2);
                g.tick(12); g.set_bc(0xD066);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7528;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7510;
                if g.should_yield() { return; }
                continue;
            }
            0x7510 => {
                g.tick(12); g.set_hl(0xCD1A);
                g.tick(12); g.set_de(0xCFCC);
                g.tick(12); g.set_bc(0xD061);
                g.pc = 0x7519;
                if g.should_yield() { return; }
            }
            0x7517 => {
                g.tick(4); let v_t = g.c; g.h = v_t;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7519;
                if g.should_yield() { return; }
                continue;
            }
            0x7519 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7528;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7520;
                if g.should_yield() { return; }
                continue;
            }
            0x7520 => {
                g.tick(16); g.push16(0x7523); g.pc = 0x7027; return;
            }
            0x7523 => {
                g.tick(8); g.alu_cp(0x40);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x7610;
                    return;
                }
                g.tick(12);
                g.pc = 0x7528;
                if g.should_yield() { return; }
                continue;
            }
            0x7528 => {
                g.tick(16); g.push16(0x752B); g.pc = 0x7B54; return;
            }
            0x752B => {
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x7610;
                    return;
                }
                g.tick(12);
                g.pc = 0x752E;
                if g.should_yield() { return; }
                continue;
            }
            0x752E => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x44);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7540;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7533;
                if g.should_yield() { return; }
                continue;
            }
            0x7533 => {
                g.tick(16); g.push16(0x7536); g.pc = 0x7027; return;
            }
            0x7536 => {
                g.tick(8); g.alu_cp(0x55);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x7606;
                    return;
                }
                g.tick(12);
                g.pc = 0x753B;
                if g.should_yield() { return; }
                continue;
            }
            0x753B => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_sub(0x44);
                g.tick(12);
                g.pc = 0x755F;
                if g.should_yield() { return; }
                continue;
            }
            0x7540 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x7546); g.pc = 0x66F1; return;
            }
            0x7546 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xD05E);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x7610;
                    return;
                }
                g.tick(12);
                g.pc = 0x7550;
                if g.should_yield() { return; }
                continue;
            }
            0x7550 => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x7610;
                    return;
                }
                g.tick(12);
                g.pc = 0x7556;
                if g.should_yield() { return; }
                continue;
            }
            0x7556 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_sub(0x12);
                g.tick(8); g.alu_cp(0x08);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x755F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x755D;
                if g.should_yield() { return; }
                continue;
            }
            0x755D => {
                g.tick(8); g.alu_sub(0x28);
                g.pc = 0x755F;
                if g.should_yield() { return; }
            }
            0x755F => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x7606;
                    return;
                }
                g.tick(12);
                g.pc = 0x7568;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_7568(g: &mut Gb) {
    loop {
        match g.pc {
            0x7568 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x24);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7575;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x756D;
                if g.should_yield() { return; }
                continue;
            }
            0x756D => {
                g.tick(8); g.alu_cp(0x44);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7575;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7571;
                if g.should_yield() { return; }
                continue;
            }
            0x7571 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7575;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7574;
                if g.should_yield() { return; }
                continue;
            }
            0x7574 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.pc = 0x7575;
                if g.should_yield() { return; }
            }
            0x7575 => {
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x75E2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x757B;
                if g.should_yield() { return; }
                continue;
            }
            0x757B => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0xCFF6);
                g.tick(12); g.set_de(0xCD26);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x758E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7588;
                if g.should_yield() { return; }
                continue;
            }
            0x7588 => {
                g.tick(12); g.set_hl(0xD025);
                g.pc = 0x758B;
                if g.should_yield() { return; }
            }
            0x758B => {
                g.tick(12); g.set_de(0xCD12);
                g.pc = 0x758E;
                if g.should_yield() { return; }
            }
            0x758E => {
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
                    g.pc = 0x759A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7599;
                if g.should_yield() { return; }
                continue;
            }
            0x7599 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x759A;
                if g.should_yield() { return; }
            }
            0x759A => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.alu_sub(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x75A5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x75A0;
                if g.should_yield() { return; }
                continue;
            }
            0x75A0 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x7603;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x75A5;
                if g.should_yield() { return; }
                continue;
            }
            0x75A5 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0x7681);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_sla(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x75C2); g.pc = 0x38A5; return;
            }
            0x75C2 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x75CA); g.pc = 0x38B2; return;
            }
            0x75CA => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x75DA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x75D4;
                if g.should_yield() { return; }
                continue;
            }
            0x75D4 => {
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF98, g.a);
                g.pc = 0x75DA;
                if g.should_yield() { return; }
            }
            0x75DA => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x75E2;
                if g.should_yield() { return; }
            }
            0x75E2 => {
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x75E8); g.pc = 0x763E; return;
            }
            0x75E8 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x44);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x75F1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x75EE;
                if g.should_yield() { return; }
                continue;
            }
            0x75EE => {
                g.tick(16); g.push16(0x75F1); g.pc = 0x7B64; return;
            }
            0x75F1 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x75F7); g.pc = 0x6FA5; return;
                }
                g.tick(12);
                g.pc = 0x75F7;
                if g.should_yield() { return; }
                continue;
            }
            0x75F7 => {
                g.tick(12); g.set_hl(0x7617);
                g.tick(16); g.push16(0x75FD); g.pc = 0x3C36; return;
            }
            0x75FD => {
                g.tick(16); g.push16(0x7600); g.pc = 0x6EB3; return;
            }
            0x7600 => {
                g.tick(16);
                g.pc = 0x6EF0;
                return;
            }
            0x7603 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.pc = 0x7606;
                if g.should_yield() { return; }
            }
            0x7606 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x44);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x760A;
                if g.should_yield() { return; }
                continue;
            }
            0x760A => {
                g.tick(12); g.set_hl(0x7B19);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x7610 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x44);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7614;
                if g.should_yield() { return; }
                continue;
            }
            0x7614 => {
                g.tick(16);
                g.pc = 0x7B29;
                return;
            }
            0x761C => {
                g.tick(12); g.set_hl(0x7639);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.a = g.read8(0xCFD2);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x762A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7627;
                if g.should_yield() { return; }
                continue;
            }
            0x7627 => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.pc = 0x762A;
                if g.should_yield() { return; }
            }
            0x762A => {
                g.tick(8); g.alu_cp(0x1A);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x762D;
                if g.should_yield() { return; }
                continue;
            }
            0x762D => {
                g.tick(8); g.alu_cp(0x44);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7630;
                if g.should_yield() { return; }
                continue;
            }
            0x7630 => {
                g.tick(12); g.set_hl(0x7634);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x763E => {
                g.tick(12); g.set_hl(0x7655);
                g.tick(8); g.c = 0x50;
                g.pc = 0x7643;
                if g.should_yield() { return; }
            }
            0x7643 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x764C;
                    return;
                }
                g.tick(8);
                g.pc = 0x7646;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_7646(g: &mut Gb) {
    loop {
        match g.pc {
            0x7646 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7643;
                    return;
                }
                g.tick(8);
                g.pc = 0x764A;
                if g.should_yield() { return; }
                continue;
            }
            0x764A => {
                g.tick(12);
                g.pc = 0x7646;
                if g.should_yield() { return; }
                continue;
            }
            0x764C => {
                g.tick(12); g.set_de(0xCF4A);
                g.tick(12); g.set_bc(0x000A);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x769B => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(12); g.set_de(0xD073);
                g.tick(12); g.set_bc(0xD069);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x76B2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x76A9;
                if g.should_yield() { return; }
                continue;
            }
            0x76A9 => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(12); g.set_de(0xCD05);
                g.tick(12); g.set_bc(0xD06E);
                g.pc = 0x76B2;
                if g.should_yield() { return; }
            }
            0x76B2 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.write8(0xCFD2, g.a);
                g.tick(12); g.write8(0xCFCC, g.a);
                g.tick(16); g.push16(0x76C1); g.pc = 0x7027; return;
            }
            0x76C1 => {
                g.tick(8); g.alu_and(0x01);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(8); g.alu_add(0xAE);
                g.tick(16);
                g.pc = 0x7B71;
                return;
            }
            0x76CD => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(12); g.set_de(0xD069);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x76DE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x76D8;
                if g.should_yield() { return; }
                continue;
            }
            0x76D8 => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(12); g.set_de(0xD06E);
                g.pc = 0x76DE;
                if g.should_yield() { return; }
            }
            0x76DE => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x76E3); g.pc = 0x7027; return;
            }
            0x76E3 => {
                g.tick(8); g.alu_and(0x01);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(8); g.alu_add(0xB0);
                g.tick(16);
                g.pc = 0x7B71;
                return;
            }
            0x76EF => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7747;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x76F4;
                if g.should_yield() { return; }
                continue;
            }
            0x76F4 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7734;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x76FA;
                if g.should_yield() { return; }
                continue;
            }
            0x76FA => {
                g.tick(12); g.a = g.read8(0xD126);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD021);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7724;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7704;
                if g.should_yield() { return; }
                continue;
            }
            0x7704 => {
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.pc = 0x7707;
                if g.should_yield() { return; }
            }
            0x7707 => {
                g.tick(16); g.push16(0x770A); g.pc = 0x7027; return;
            }
            0x770A => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7707;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x770D;
                if g.should_yield() { return; }
                continue;
            }
            0x770D => {
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7724;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7714;
                if g.should_yield() { return; }
                continue;
            }
            0x7714 => {
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x7719); g.pc = 0x372F; return;
            }
            0x7719 => {
                g.tick(12); g.a = g.read8(0xCFD1);
                g.tick(8); g.alu_cp(0x64);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x7B39;
                    return;
                }
                g.tick(12);
                g.pc = 0x7721;
                if g.should_yield() { return; }
                continue;
            }
            0x7721 => {
                g.tick(16);
                g.pc = 0x7B2E;
                return;
            }
            0x7724 => {
                g.tick(16); g.push16(0x7727); g.pc = 0x4E08; return;
            }
            0x7727 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD077, g.a);
                g.tick(12); g.a = g.read8(0xCFD1);
                g.tick(12);
                g.pc = 0x779A;
                return;
            }
            0x7734 => {
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x7739); g.pc = 0x372F; return;
            }
            0x7739 => {
                g.tick(12); g.set_hl(0x7B44);
                g.tick(12); g.a = g.read8(0xCFD1);
                g.tick(8); g.alu_cp(0x64);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x3C36;
                    return;
                }
                g.tick(12);
                g.pc = 0x7744;
                if g.should_yield() { return; }
                continue;
            }
            0x7744 => {
                g.tick(16);
                g.pc = 0x7B2E;
                return;
            }
            0x7747 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7787;
                    return;
                }
                g.tick(8);
                g.pc = 0x774D;
                if g.should_yield() { return; }
                continue;
            }
            0x774D => {
                g.tick(12); g.a = g.read8(0xD021);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD126);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7777;
                    return;
                }
                g.tick(8);
                g.pc = 0x7757;
                if g.should_yield() { return; }
                continue;
            }
            0x7757 => {
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.pc = 0x775A;
                if g.should_yield() { return; }
            }
            0x775A => {
                g.tick(16); g.push16(0x775D); g.pc = 0x7027; return;
            }
            0x775D => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x775A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7760;
                if g.should_yield() { return; }
                continue;
            }
            0x7760 => {
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                g.pc = 0x7765;
                if g.should_yield() { return; }
            }
            0x7765 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7777;
                    return;
                }
                g.tick(8);
                g.pc = 0x7767;
                if g.should_yield() { return; }
                continue;
            }
            0x7767 => {
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x776C); g.pc = 0x372F; return;
            }
            0x776C => {
                g.tick(12); g.a = g.read8(0xCFCB);
                g.tick(8); g.alu_cp(0x64);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x7B39;
                    return;
                }
                g.tick(12);
                g.pc = 0x7774;
                if g.should_yield() { return; }
                continue;
            }
            0x7774 => {
                g.tick(16);
                g.pc = 0x7B2E;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_7777(g: &mut Gb) {
    loop {
        match g.pc {
            0x7777 => {
                g.tick(16); g.push16(0x777A); g.pc = 0x4E08; return;
            }
            0x777A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD077, g.a);
                g.tick(12); g.a = g.read8(0xCFCB);
                g.tick(12);
                g.pc = 0x779A;
                if g.should_yield() { return; }
                continue;
            }
            0x7787 => {
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x778C); g.pc = 0x372F; return;
            }
            0x778C => {
                g.tick(12); g.set_hl(0x7B44);
                g.tick(12); g.a = g.read8(0xCFCB);
                g.tick(8); g.alu_cp(0x64);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x3C36;
                    return;
                }
                g.tick(12);
                g.pc = 0x7797;
                if g.should_yield() { return; }
                continue;
            }
            0x7797 => {
                g.tick(16);
                g.pc = 0x7B29;
                return;
            }
            0x779A => {
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x779E); g.pc = 0x7B94; return;
            }
            0x779E => {
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x77A3); g.pc = 0x372F; return;
            }
            0x77A3 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.set_hl(0x77B8);
                g.tick(8); g.alu_cp(0x64);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x77B5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x77AB;
                if g.should_yield() { return; }
                continue;
            }
            0x77AB => {
                g.tick(12); g.set_hl(0x77BD);
                g.tick(8); g.alu_cp(0x2E);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x77B5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x77B2;
                if g.should_yield() { return; }
                continue;
            }
            0x77B2 => {
                g.tick(12); g.set_hl(0x77C2);
                g.pc = 0x77B5;
                if g.should_yield() { return; }
            }
            0x77B5 => {
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x77C7 => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(12); g.set_de(0xD069);
                g.tick(12); g.set_bc(0xD073);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x77DE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x77D5;
                if g.should_yield() { return; }
                continue;
            }
            0x77D5 => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(12); g.set_de(0xD06E);
                g.tick(12); g.set_bc(0xCD05);
                g.pc = 0x77DE;
                if g.should_yield() { return; }
            }
            0x77DE => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x77E1;
                if g.should_yield() { return; }
                continue;
            }
            0x77E1 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCFD2);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x77EE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x77EB;
                if g.should_yield() { return; }
                continue;
            }
            0x77EB => {
                g.tick(12); g.set_hl(0xCFCC);
                g.pc = 0x77EE;
                if g.should_yield() { return; }
            }
            0x77EE => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x4D);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x780C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x77F3;
                if g.should_yield() { return; }
                continue;
            }
            0x77F3 => {
                g.tick(8); g.alu_cp(0x2C);
                g.tick(8); g.a = 0x02;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7809;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x77F9;
                if g.should_yield() { return; }
                continue;
            }
            0x77F9 => {
                g.tick(16); g.push16(0x77FC); g.pc = 0x7027; return;
            }
            0x77FC => {
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7807;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7802;
                if g.should_yield() { return; }
                continue;
            }
            0x7802 => {
                g.tick(16); g.push16(0x7805); g.pc = 0x7027; return;
            }
            0x7805 => {
                g.tick(8); g.alu_and(0x03);
                g.pc = 0x7807;
                if g.should_yield() { return; }
            }
            0x7807 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x7809;
                if g.should_yield() { return; }
            }
            0x7809 => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x780C => {
                g.tick(8); g.a = 0x02;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x7809;
                if g.should_yield() { return; }
                continue;
            }
            0x7811 => {
                g.tick(16); g.push16(0x7814); g.pc = 0x7B54; return;
            }
            0x7814 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7815;
                if g.should_yield() { return; }
                continue;
            }
            0x7815 => {
                g.tick(12); g.set_hl(0xD066);
                g.pc = 0x7818;
                if g.should_yield() { return; }
            }
            0x7817 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7818;
                if g.should_yield() { return; }
                continue;
            }
            0x7818 => {
                g.tick(12); g.set_de(0xCFD2);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.pc = 0x781E;
                if g.should_yield() { return; }
            }
            0x781E => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7826;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7820;
                if g.should_yield() { return; }
                continue;
            }
            0x7820 => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(12); g.set_de(0xCFCC);
                g.pc = 0x7826;
                if g.should_yield() { return; }
            }
            0x7826 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(16); g.push16(0x782E); g.pc = 0x79AA; return;
                }
                g.tick(12);
                g.pc = 0x782E;
                if g.should_yield() { return; }
                continue;
            }
            0x782E => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x1F);
                g.tick(8); g.b = 0x1A;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7837;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7835;
                if g.should_yield() { return; }
                continue;
            }
            0x7835 => {
                g.tick(8); g.b = 0x4D;
                g.pc = 0x7837;
                if g.should_yield() { return; }
            }
            0x7837 => {
                g.tick(16); g.push16(0x783A); g.pc = 0x7027; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

