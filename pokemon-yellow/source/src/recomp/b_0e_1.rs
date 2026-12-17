// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x0E (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_0e_5b23(g: &mut Gb) {
    loop {
        match g.pc {
            0x5B23 => {
                g.tick(12); g.set_hl(0xCD6D);
                g.pc = 0x5B26;
                if g.should_yield() { return; }
            }
            0x5B26 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x50);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B2F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B2B;
                if g.should_yield() { return; }
                continue;
            }
            0x5B2B => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12);
                g.pc = 0x5B26;
                if g.should_yield() { return; }
                continue;
            }
            0x5B2F => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCD6C, g.a);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.a = 0x4E;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B50;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B3E;
                if g.should_yield() { return; }
                continue;
            }
            0x5B3E => {
                g.tick(12);
                g.pc = 0x5B0E;
                return;
            }
            0x5B40 => {
                g.tick(8); g.a = 0xE3;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B50;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B4A;
                if g.should_yield() { return; }
                continue;
            }
            0x5B4A => {
                g.tick(8); g.a = 0x4E;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12);
                g.pc = 0x5B40;
                if g.should_yield() { return; }
                continue;
            }
            0x5B50 => {
                g.tick(8); g.a = 0x50;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B54 => {
                g.tick(12); g.a = g.read8(0xD11A);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B65;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B5B;
                if g.should_yield() { return; }
                continue;
            }
            0x5B5B => {
                g.tick(12); g.set_hl(0xD89B);
                g.tick(12); g.set_de(0xD9AB);
                g.tick(8); g.a = 0x06;
                g.tick(12);
                g.pc = 0x5B97;
                if g.should_yield() { return; }
                continue;
            }
            0x5B65 => {
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B73;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B69;
                if g.should_yield() { return; }
                continue;
            }
            0x5B69 => {
                g.tick(12); g.set_hl(0xD162);
                g.tick(12); g.set_de(0xD272);
                g.tick(8); g.a = 0x05;
                g.tick(12);
                g.pc = 0x5B97;
                if g.should_yield() { return; }
                continue;
            }
            0x5B73 => {
                g.tick(8); g.alu_cp(0x05);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B81;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B77;
                if g.should_yield() { return; }
                continue;
            }
            0x5B77 => {
                g.tick(12); g.set_hl(0xCF7A);
                g.tick(12); g.set_de(0x4000);
                g.tick(8); g.a = 0x01;
                g.tick(12);
                g.pc = 0x5B97;
                if g.should_yield() { return; }
                continue;
            }
            0x5B81 => {
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B8F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B85;
                if g.should_yield() { return; }
                continue;
            }
            0x5B85 => {
                g.tick(12); g.set_hl(0xD31C);
                g.tick(12); g.set_de(0x45B7);
                g.tick(8); g.a = 0x04;
                g.tick(12);
                g.pc = 0x5B97;
                if g.should_yield() { return; }
                continue;
            }
            0x5B8F => {
                g.tick(12); g.set_hl(0xCF7A);
                g.tick(12); g.set_de(0x45B7);
                g.tick(8); g.a = 0x04;
                g.pc = 0x5B97;
                if g.should_yield() { return; }
            }
            0x5B97 => {
                g.tick(12); g.write8(0xD0B5, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xCF8A, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xCF8B, g.a);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12); g.write8(0xCF8C, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xCF8D, g.a);
                g.tick(12); g.set_bc(0x4494);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xCF8E, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCF8F, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5BB6 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5BBB;
                if g.should_yield() { return; }
                continue;
            }
            0x5BBB => {
                g.tick(12); g.set_hl(0xD89B);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD030);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(12); g.set_hl(0x5DD1);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD05C);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x5BD5;
                if g.should_yield() { return; }
            }
            0x5BD5 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BDE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BD8;
                if g.should_yield() { return; }
                continue;
            }
            0x5BD8 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BD8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BDC;
                if g.should_yield() { return; }
                continue;
            }
            0x5BDC => {
                g.tick(12);
                g.pc = 0x5BD5;
                if g.should_yield() { return; }
                continue;
            }
            0x5BDE => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BFA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BE3;
                if g.should_yield() { return; }
                continue;
            }
            0x5BE3 => {
                g.tick(12); g.write8(0xD126, g.a);
                g.pc = 0x5BE6;
                if g.should_yield() { return; }
            }
            0x5BE6 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5C11;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5BEB;
                if g.should_yield() { return; }
                continue;
            }
            0x5BEB => {
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x5BF7); g.pc = 0x391C; return;
            }
            0x5BF7 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x5BE6;
                if g.should_yield() { return; }
                continue;
            }
            0x5BFA => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C11;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BFE;
                if g.should_yield() { return; }
                continue;
            }
            0x5BFE => {
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x5C0E); g.pc = 0x391C; return;
            }
            0x5C0E => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x5BFA;
                if g.should_yield() { return; }
                continue;
            }
            0x5C11 => {
                g.tick(12); g.a = g.read8(0xD030);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD05C);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0x5C6B);
                g.pc = 0x5C1C;
                if g.should_yield() { return; }
            }
            0x5C1C => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C4C;
                    return;
                }
                g.tick(8);
                g.pc = 0x5C21;
                if g.should_yield() { return; }
                continue;
            }
            0x5C21 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C46;
                    return;
                }
                g.tick(8);
                g.pc = 0x5C24;
                if g.should_yield() { return; }
                continue;
            }
            0x5C24 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C46;
                    return;
                }
                g.tick(8);
                g.pc = 0x5C28;
                if g.should_yield() { return; }
                continue;
            }
            0x5C28 => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.pc = 0x5C2A;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0e_5c2a(g: &mut Gb) {
    loop {
        match g.pc {
            0x5C2A => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5C4C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5C30;
                if g.should_yield() { return; }
                continue;
            }
            0x5C30 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0xD8AB);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x5C3A); g.pc = 0x3A74; return;
            }
            0x5C3A => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x5C2A;
                if g.should_yield() { return; }
                continue;
            }
            0x5C46 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C46;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C4A;
                if g.should_yield() { return; }
                continue;
            }
            0x5C4A => {
                g.tick(12);
                g.pc = 0x5C1C;
                return;
            }
            0x5C4C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_de(0xD078);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.a = g.read8(0xD126);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x5C59;
                if g.should_yield() { return; }
            }
            0x5C59 => {
                g.tick(12); g.set_hl(0xD046);
                g.tick(8); g.c = 0x02;
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.a = 0x0B;
                g.tick(16); g.push16(0x5C64); g.pc = 0x3EB4; return;
            }
            0x5C64 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C59;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C6A;
                if g.should_yield() { return; }
                continue;
            }
            0x5C6A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x65B2 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65F0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65B8;
                if g.should_yield() { return; }
                continue;
            }
            0x65B8 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65F0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65BF;
                if g.should_yield() { return; }
                continue;
            }
            0x65BF => {
                g.tick(12); g.a = g.read8(0xD066);
                g.tick(8); g.alu_and(0x13);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65F0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65C6;
                if g.should_yield() { return; }
                continue;
            }
            0x65C6 => {
                g.tick(12); g.a = g.read8(0xD067);
                g.tick(8); g.alu_and(0x40);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65F0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65CD;
                if g.should_yield() { return; }
                continue;
            }
            0x65CD => {
                g.tick(12); g.a = g.read8(0xD030);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x65F2);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xCCDF);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65F0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65E0;
                if g.should_yield() { return; }
                continue;
            }
            0x65E0 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65E9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65E4;
                if g.should_yield() { return; }
                continue;
            }
            0x65E4 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCCDF, g.a);
                g.pc = 0x65E9;
                if g.should_yield() { return; }
            }
            0x65E9 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(16); g.push16(0x65EF); g.pc = 0x3E6D; return;
            }
            0x65EF => {
                g.tick(4); g.pc = g.hl(); return;
            }
            0x65F0 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6677 => {
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.set_bc(0x671D);
                g.pc = 0x667F;
                if g.should_yield() { return; }
            }
            0x667F => {
                g.tick(8); g.alu_cp(0x40);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6682;
                if g.should_yield() { return; }
                continue;
            }
            0x6682 => {
                g.tick(16);
                g.pc = 0x67C0;
                return;
            }
            0x6685 => {
                g.tick(8); g.alu_cp(0x20);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6688;
                if g.should_yield() { return; }
                continue;
            }
            0x6688 => {
                g.tick(16);
                g.pc = 0x6888;
                return;
            }
            0x668B => {
                g.tick(8); g.alu_cp(0x40);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x668E;
                if g.should_yield() { return; }
                continue;
            }
            0x668E => {
                g.tick(16);
                g.pc = 0x684B;
                return;
            }
            0x6691 => {
                g.tick(8); g.alu_cp(0x40);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6694;
                if g.should_yield() { return; }
                continue;
            }
            0x6694 => {
                g.tick(16);
                g.pc = 0x6888;
                return;
            }
            0x6697 => {
                g.tick(8); g.alu_cp(0x40);
                g.tick(8); g.a = 0x0A;
                g.tick(16); g.push16(0x669E); g.pc = 0x6865; return;
            }
            0x669E => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x676C;
                    return;
                }
                g.tick(12);
                g.pc = 0x66A1;
                if g.should_yield() { return; }
                continue;
            }
            0x66A1 => {
                g.tick(8); g.a = 0x05;
                g.tick(16); g.push16(0x66A6); g.pc = 0x6865; return;
            }
            0x66A6 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x66A7;
                if g.should_yield() { return; }
                continue;
            }
            0x66A7 => {
                g.tick(16);
                g.pc = 0x67C0;
                return;
            }
            0x66AA => {
                g.tick(12); g.a = g.read8(0xCFE8);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x66AF;
                if g.should_yield() { return; }
                continue;
            }
            0x66AF => {
                g.tick(16);
                g.pc = 0x681C;
                return;
            }
            0x66B2 => {
                g.tick(8); g.alu_cp(0x40);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x66B5;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0e_66b5(g: &mut Gb) {
    loop {
        match g.pc {
            0x66B5 => {
                g.tick(16);
                g.pc = 0x688E;
                return;
            }
            0x66B8 => {
                g.tick(8); g.alu_cp(0x40);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x66BB;
                if g.should_yield() { return; }
                continue;
            }
            0x66BB => {
                g.tick(16);
                g.pc = 0x6894;
                return;
            }
            0x66BE => {
                g.tick(8); g.alu_cp(0x80);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x66C1;
                if g.should_yield() { return; }
                continue;
            }
            0x66C1 => {
                g.tick(8); g.a = 0x0A;
                g.tick(16); g.push16(0x66C6); g.pc = 0x6865; return;
            }
            0x66C6 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x66C7;
                if g.should_yield() { return; }
                continue;
            }
            0x66C7 => {
                g.tick(16);
                g.pc = 0x6766;
                return;
            }
            0x66CA => {
                g.tick(8); g.alu_cp(0x20);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x66CD;
                if g.should_yield() { return; }
                continue;
            }
            0x66CD => {
                g.tick(16);
                g.pc = 0x6888;
                return;
            }
            0x66D0 => {
                g.tick(8); g.alu_cp(0x40);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x66D3;
                if g.should_yield() { return; }
                continue;
            }
            0x66D3 => {
                g.tick(8); g.a = 0x0A;
                g.tick(16); g.push16(0x66D8); g.pc = 0x6865; return;
            }
            0x66D8 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x66D9;
                if g.should_yield() { return; }
                continue;
            }
            0x66D9 => {
                g.tick(16);
                g.pc = 0x6766;
                return;
            }
            0x66DC => {
                g.tick(8); g.alu_cp(0x40);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x66DF;
                if g.should_yield() { return; }
                continue;
            }
            0x66DF => {
                g.tick(16);
                g.pc = 0x688E;
                return;
            }
            0x66E2 => {
                g.tick(8); g.alu_cp(0x20);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x66E5;
                if g.should_yield() { return; }
                continue;
            }
            0x66E5 => {
                g.tick(8); g.a = 0x05;
                g.tick(16); g.push16(0x66EA); g.pc = 0x6865; return;
            }
            0x66EA => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x66EB;
                if g.should_yield() { return; }
                continue;
            }
            0x66EB => {
                g.tick(16);
                g.pc = 0x6760;
                return;
            }
            0x66EE => {
                g.tick(8); g.alu_cp(0x20);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x66F1;
                if g.should_yield() { return; }
                continue;
            }
            0x66F1 => {
                g.tick(8); g.a = 0x05;
                g.tick(16); g.push16(0x66F6); g.pc = 0x6865; return;
            }
            0x66F6 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x66F7;
                if g.should_yield() { return; }
                continue;
            }
            0x66F7 => {
                g.tick(16);
                g.pc = 0x6736;
                return;
            }
            0x66FA => {
                g.tick(8); g.alu_cp(0x80);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x66FD;
                if g.should_yield() { return; }
                continue;
            }
            0x66FD => {
                g.tick(8); g.a = 0x05;
                g.tick(16); g.push16(0x6702); g.pc = 0x6865; return;
            }
            0x6702 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6703;
                if g.should_yield() { return; }
                continue;
            }
            0x6703 => {
                g.tick(16);
                g.pc = 0x6766;
                return;
            }
            0x6706 => {
                g.tick(8); g.alu_cp(0x40);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6709;
                if g.should_yield() { return; }
                continue;
            }
            0x6709 => {
                g.tick(16);
                g.pc = 0x688E;
                return;
            }
            0x670C => {
                g.tick(8); g.alu_cp(0x14);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x67C0;
                    return;
                }
                g.tick(12);
                g.pc = 0x6711;
                if g.should_yield() { return; }
                continue;
            }
            0x6711 => {
                g.tick(8); g.alu_cp(0x80);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6714;
                if g.should_yield() { return; }
                continue;
            }
            0x6714 => {
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x6719); g.pc = 0x6865; return;
            }
            0x6719 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x671A;
                if g.should_yield() { return; }
                continue;
            }
            0x671A => {
                g.tick(16);
                g.pc = 0x6766;
                return;
            }
            0x671D => {
                g.tick(8); g.alu_cp(0x80);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6720;
                if g.should_yield() { return; }
                continue;
            }
            0x6720 => {
                g.tick(8); g.a = 0x05;
                g.tick(16); g.push16(0x6725); g.pc = 0x6865; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0e_6725(g: &mut Gb) {
    loop {
        match g.pc {
            0x6725 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6726;
                if g.should_yield() { return; }
                continue;
            }
            0x6726 => {
                g.tick(16);
                g.pc = 0x676C;
                if g.should_yield() { return; }
                continue;
            }
            0x6729 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x672B => {
                g.tick(12); g.set_hl(0xCCDF);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6731 => {
                g.tick(8); g.a = 0x8E;
                g.tick(16);
                g.pc = 0x3736;
                return;
            }
            0x6736 => {
                g.tick(16); g.push16(0x6739); g.pc = 0x6827; return;
            }
            0x6739 => {
                g.tick(8); g.a = 0x10;
                g.tick(12); g.write8(0xCF05, g.a);
                g.tick(12); g.set_de(0xCEEB);
                g.tick(12); g.set_hl(0xCFE6);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.set_hl(0xCFF4);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.write8(0xCEE9, g.a);
                g.tick(12); g.write8(0xCFE6, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.write8(0xCEEA, g.a);
                g.tick(12); g.write8(0xCFE5, g.a);
                g.tick(12);
                g.pc = 0x67AE;
                if g.should_yield() { return; }
                continue;
            }
            0x6760 => {
                g.tick(8); g.a = 0x14;
                g.tick(8); g.b = 0x14;
                g.tick(12);
                g.pc = 0x6770;
                if g.should_yield() { return; }
                continue;
            }
            0x6766 => {
                g.tick(8); g.a = 0x13;
                g.tick(8); g.b = 0x32;
                g.tick(12);
                g.pc = 0x6770;
                if g.should_yield() { return; }
                continue;
            }
            0x676C => {
                g.tick(8); g.a = 0x12;
                g.tick(8); g.b = 0xC8;
                g.pc = 0x6770;
                if g.should_yield() { return; }
            }
            0x6770 => {
                g.tick(12); g.write8(0xCF05, g.a);
                g.tick(12); g.set_hl(0xCFE6);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEEB, g.a);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(12); g.write8(0xCEED, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEEC, g.a);
                g.tick(12); g.write8(0xCEEE, g.a);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x678D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6788;
                if g.should_yield() { return; }
                continue;
            }
            0x6788 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xCEEE, g.a);
                g.pc = 0x678D;
                if g.should_yield() { return; }
            }
            0x678D => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_de(0xCFF4);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(12); g.write8(0xCEE9, g.a);
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(12); g.write8(0xCEEA, g.a);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x67AE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x67A2;
                if g.should_yield() { return; }
                continue;
            }
            0x67A2 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(12); g.write8(0xCEED, g.a);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xCEEE, g.a);
                g.pc = 0x67AE;
                if g.should_yield() { return; }
            }
            0x67AE => {
                g.tick(16); g.push16(0x67B1); g.pc = 0x68CB; return;
            }
            0x67B1 => {
                g.tick(12); g.set_hl(0xC3CA);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF93, g.a);
                g.tick(8); g.a = 0x48;
                g.tick(16); g.push16(0x67BD); g.pc = 0x3EB4; return;
            }
            0x67BD => {
                g.tick(16);
                g.pc = 0x672B;
                if g.should_yield() { return; }
                continue;
            }
            0x67C0 => {
                g.tick(12); g.a = g.read8(0xD89B);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0xD8A4);
                g.tick(8); g.d = 0x00;
                g.pc = 0x67C9;
                if g.should_yield() { return; }
            }
            0x67C9 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x67D0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x67CF;
                if g.should_yield() { return; }
                continue;
            }
            0x67CF => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x67D0;
                if g.should_yield() { return; }
            }
            0x67D0 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_bc(0x002C);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x67C9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x67D9;
                if g.should_yield() { return; }
                continue;
            }
            0x67D9 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x67E1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x67DF;
                if g.should_yield() { return; }
                continue;
            }
            0x67DF => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x67E1 => {
                g.tick(12); g.a = g.read8(0xCFE7);
                g.tick(12); g.set_hl(0xD8A4);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x67ED); g.pc = 0x3A74; return;
            }
            0x67ED => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_hl(0xCFE5);
                g.tick(12); g.set_bc(0x0004);
                g.tick(16); g.push16(0x67F8); g.pc = 0x00B1; return;
            }
            0x67F8 => {
                g.tick(12); g.set_hl(0x6817);
                g.tick(16); g.push16(0x67FE); g.pc = 0x3C36; return;
            }
            0x67FE => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD11C, g.a);
                g.tick(12); g.set_hl(0x4973);
                g.tick(8); g.b = 0x0F;
                g.tick(16); g.push16(0x680B); g.pc = 0x3E84; return;
            }
            0x680B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD11C, g.a);
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6815;
                if g.should_yield() { return; }
                continue;
            }
            0x6815 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x681C => {
                g.tick(16); g.push16(0x681F); g.pc = 0x6731; return;
            }
            0x681F => {
                g.tick(16); g.push16(0x6822); g.pc = 0x6827; return;
            }
            0x6822 => {
                g.tick(8); g.a = 0x34;
                g.tick(16);
                g.pc = 0x68C2;
                return;
            }
            0x6827 => {
                g.tick(12); g.a = g.read8(0xCFE7);
                g.tick(12); g.set_hl(0xD8A7);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x6833); g.pc = 0x3A74; return;
            }
            0x6833 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xCFE8, g.a);
                g.tick(12); g.set_hl(0xD068);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x684B => {
                g.tick(16); g.push16(0x684E); g.pc = 0x6731; return;
            }
            0x684E => {
                g.tick(12); g.set_hl(0xD067);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x37;
                g.tick(16);
                g.pc = 0x68C2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0e_6865(g: &mut Gb) {
    loop {
        match g.pc {
            0x6865 => {
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(12); g.set_hl(0xCFF3);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF95, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.b = 0x02;
                g.tick(16); g.push16(0x6875); g.pc = 0x38B2; return;
            }
            0x6875 => {
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0xCFE6);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6885;
                if g.should_yield() { return; }
                continue;
            }
            0x6885 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6888 => {
                g.tick(8); g.b = 0x0A;
                g.tick(8); g.a = 0x41;
                g.tick(12);
                g.pc = 0x689E;
                if g.should_yield() { return; }
                continue;
            }
            0x688E => {
                g.tick(8); g.b = 0x0B;
                g.tick(8); g.a = 0x42;
                g.tick(12);
                g.pc = 0x689E;
                if g.should_yield() { return; }
                continue;
            }
            0x6894 => {
                g.tick(8); g.b = 0x0C;
                g.tick(8); g.a = 0x43;
                g.tick(12);
                g.pc = 0x689E;
                if g.should_yield() { return; }
                continue;
            }
            0x689E => {
                g.tick(12); g.write8(0xCF05, g.a);
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x68A5); g.pc = 0x68CB; return;
            }
            0x68A5 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12); g.set_hl(0xCFCC);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = 0xAF;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x73DE);
                g.tick(8); g.b = 0x0F;
                g.tick(16); g.push16(0x68BA); g.pc = 0x3E84; return;
            }
            0x68BA => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x672B;
                return;
            }
            0x68C2 => {
                g.tick(12); g.write8(0xCF05, g.a);
                g.tick(16); g.push16(0x68C8); g.pc = 0x68CB; return;
            }
            0x68C8 => {
                g.tick(16);
                g.pc = 0x672B;
                return;
            }
            0x68CB => {
                g.tick(12); g.a = g.read8(0xCF05);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x68D4); g.pc = 0x2EC4; return;
            }
            0x68D4 => {
                g.tick(12); g.set_hl(0x68DA);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x68DF => {
                g.tick(16); g.push16(0x68E2); g.pc = 0x68F3; return;
            }
            0x68E2 => {
                g.tick(16); g.push16(0x68E5); g.pc = 0x68FF; return;
            }
            0x68E5 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x68EA;
                if g.should_yield() { return; }
                continue;
            }
            0x68EA => {
                g.tick(16);
                g.pc = 0x6921;
                if g.should_yield() { return; }
                continue;
            }
            0x68ED => {
                g.tick(16); g.push16(0x68F0); g.pc = 0x68F3; return;
            }
            0x68F0 => {
                g.tick(16);
                g.pc = 0x6921;
                if g.should_yield() { return; }
                continue;
            }
            0x68F3 => {
                g.tick(12); g.set_de(0x6A28);
                g.tick(12); g.set_hl(0x8310);
                g.tick(12); g.set_bc(0x0E04);
                g.tick(16);
                g.pc = 0x15FE;
                return;
            }
            0x68FF => {
                g.tick(16); g.push16(0x6902); g.pc = 0x69A3; return;
            }
            0x6902 => {
                g.tick(12); g.set_hl(0xD16A);
                g.tick(12); g.set_de(0xD162);
                g.tick(16); g.push16(0x690B); g.pc = 0x6945; return;
            }
            0x690B => {
                g.tick(8); g.a = 0x60;
                g.tick(12); g.set_hl(0xD080);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xCD3E, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xDEF4, g.a);
                g.tick(12); g.set_hl(0xC300);
                g.tick(16);
                g.pc = 0x6980;
                return;
            }
            0x6921 => {
                g.tick(16); g.push16(0x6924); g.pc = 0x69BA; return;
            }
            0x6924 => {
                g.tick(12); g.set_hl(0xD8A3);
                g.tick(12); g.set_de(0xD89B);
                g.tick(16); g.push16(0x692D); g.pc = 0x6945; return;
            }
            0x692D => {
                g.tick(12); g.set_hl(0xD080);
                g.tick(8); g.a = 0x48;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x20);
                g.tick(8); g.a = 0xF8;
                g.tick(12); g.write8(0xCD3E, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xDEF4, g.a);
                g.tick(12); g.set_hl(0xC318);
                g.tick(16);
                g.pc = 0x6980;
                return;
            }
            0x6945 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_de(0xCEE9);
                g.tick(8); g.c = 0x06;
                g.tick(8); g.a = 0x34;
                g.pc = 0x694E;
                if g.should_yield() { return; }
            }
            0x694E => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x694E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6953;
                if g.should_yield() { return; }
                continue;
            }
            0x6953 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.set_de(0xCEE9);
                g.pc = 0x6957;
                if g.should_yield() { return; }
            }
            0x6957 => {
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x695B); g.pc = 0x6961; return;
            }
            0x695B => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6957;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6960;
                if g.should_yield() { return; }
                continue;
            }
            0x6960 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6961 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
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
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.b = 0x33;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6977;
                    return;
                }
                g.tick(8);
                g.pc = 0x696C;
                if g.should_yield() { return; }
                continue;
            }
            0x696C => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.b = 0x32;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6979;
                    return;
                }
                g.tick(8);
                g.pc = 0x6974;
                if g.should_yield() { return; }
                continue;
            }
            0x6974 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(12);
                g.pc = 0x6979;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0e_6977(g: &mut Gb) {
    loop {
        match g.pc {
            0x6977 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x6979;
                if g.should_yield() { return; }
            }
            0x6979 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.set_bc(0x0028);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6980 => {
                g.tick(12); g.set_de(0xCEE9);
                g.tick(8); g.c = 0x06;
                g.pc = 0x6985;
                if g.should_yield() { return; }
            }
            0x6985 => {
                g.tick(12); g.a = g.read8(0xD081);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD080);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xDEF4);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD080);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(12); g.write8(0xD080, g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6985;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x69A2;
                if g.should_yield() { return; }
                continue;
            }
            0x69A2 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x69A3 => {
                g.tick(12); g.set_hl(0x69B7);
                g.tick(12); g.set_de(0xCD3F);
                g.tick(12); g.set_bc(0x0003);
                g.tick(16); g.push16(0x69AF); g.pc = 0x00B1; return;
            }
            0x69AF => {
                g.tick(12); g.set_hl(0xC47A);
                g.tick(12); g.set_de(0xFFFF);
                g.tick(12);
                g.pc = 0x69D1;
                if g.should_yield() { return; }
                continue;
            }
            0x69BA => {
                g.tick(12); g.set_hl(0x69CE);
                g.tick(12); g.set_de(0xCD3F);
                g.tick(12); g.set_bc(0x0003);
                g.tick(16); g.push16(0x69C6); g.pc = 0x00B1; return;
            }
            0x69C6 => {
                g.tick(12); g.set_hl(0xC3C9);
                g.tick(12); g.set_de(0x0001);
                g.tick(12);
                g.pc = 0x69D1;
                if g.should_yield() { return; }
                continue;
            }
            0x69D1 => {
                g.tick(8); g.write8(g.hl(), 0x73);
                g.tick(12); g.set_bc(0x0014);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xCD40);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x08;
                g.pc = 0x69DD;
                if g.should_yield() { return; }
            }
            0x69DD => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.write8(g.hl(), 0x76);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x69DD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x69E3;
                if g.should_yield() { return; }
                continue;
            }
            0x69E3 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12); g.a = g.read8(0xCD41);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x69E9 => {
                g.tick(16); g.push16(0x69EC); g.pc = 0x68F3; return;
            }
            0x69EC => {
                g.tick(12); g.set_hl(0xD16A);
                g.tick(12); g.set_de(0xD162);
                g.tick(16); g.push16(0x69F5); g.pc = 0x6945; return;
            }
            0x69F5 => {
                g.tick(12); g.set_hl(0xD080);
                g.tick(8); g.a = 0x50;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x40);
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xCD3E, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xDEF4, g.a);
                g.tick(12); g.set_hl(0xC300);
                g.tick(16); g.push16(0x6A0C); g.pc = 0x6980; return;
            }
            0x6A0C => {
                g.tick(12); g.set_hl(0xD8A3);
                g.tick(12); g.set_de(0xD89B);
                g.tick(16); g.push16(0x6A15); g.pc = 0x6945; return;
            }
            0x6A15 => {
                g.tick(12); g.set_hl(0xD080);
                g.tick(8); g.a = 0x50;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x68);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xDEF4, g.a);
                g.tick(12); g.set_hl(0xC318);
                g.tick(16);
                g.pc = 0x6980;
                if g.should_yield() { return; }
                continue;
            }
            0x6BB4 => {
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); let v_t = g.e; g.alu_or(v_t);
                g.tick(4); let v_t = g.e; g.alu_or(v_t);
                g.tick(8); g.push16(0x6BB9); g.pc = 0x0008; return;
            }
            0x6BB9 => {
                g.tick(8); g.push16(0x6BBA); g.pc = 0x0008; return;
            }
            0x6BBA => {
                g.tick(16); g.push16(0x6BBD); g.pc = 0xCDCD; return;
            }
            0x6BBD => {
                g.tick(16); g.push16(0x6BC0); g.pc = 0xCFCF; return;
            }
            0x6BC0 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6BC1;
                if g.should_yield() { return; }
                continue;
            }
            0x6BC1 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6BC2;
                if g.should_yield() { return; }
                continue;
            }
            0x6BC2 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6BC3;
                if g.should_yield() { return; }
                continue;
            }
            0x6BC3 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6BC4;
                if g.should_yield() { return; }
                continue;
            }
            0x6BC4 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6BC5;
                if g.should_yield() { return; }
                continue;
            }
            0x6BC5 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6BC6;
                if g.should_yield() { return; }
                continue;
            }
            0x6BC6 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6BC7;
                if g.should_yield() { return; }
                continue;
            }
            0x6BC7 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6BC8;
                if g.should_yield() { return; }
                continue;
            }
            0x6BC8 => {
                g.tick(4); let v_t = g.a; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(4); let v_t = g.a; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.alu_sbc(v_t);
                g.tick(8); g.a = g.read8(0xFFF0);
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(8); g.a = g.read8(0xFFF0);
                g.tick(8); g.a = g.read8(0xFFF0);
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); g.op_rla();
                g.tick(4); g.op_rla();
                g.tick(4); g.op_rla();
                g.tick(4); g.op_rla();
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(8);
                g.e = g.e | 0x02;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_and(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_and(v_t);
                g.tick(4); let v_t = g.e; g.alu_and(v_t);
                g.tick(4); let v_t = g.e; g.alu_and(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6BF5;
                if g.should_yield() { return; }
                continue;
            }
            0x6BF5 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6BF6;
                if g.should_yield() { return; }
                continue;
            }
            0x6BF6 => {
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.pc = 0x6BF8;
                return;
            }
            0x6DB8 => {
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x6DC6); g.pc = 0x71CC; return;
            }
            0x6DC6 => {
                g.tick(8); g.a = g.read8(0xFFD7);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD120, g.a);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0xD162);
                g.tick(8); g.push16(g.hl());
                g.pc = 0x6DD8;
                if g.should_yield() { return; }
            }
            0x6DD8 => {
                g.tick(12); g.set_hl(0xCF91);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6F8F;
                    return;
                }
                g.tick(12);
                g.pc = 0x6DE4;
                if g.should_yield() { return; }
                continue;
            }
            0x6DE4 => {
                g.tick(12); g.write8(0xCEE9, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(8); g.b = 0x02;
                g.tick(16); g.push16(0x6DF4); g.pc = 0x71CC; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0e_6df4(g: &mut Gb) {
    loop {
        match g.pc {
            0x6DF4 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6DD8;
                    return;
                }
                g.tick(12);
                g.pc = 0x6DF9;
                if g.should_yield() { return; }
                continue;
            }
            0x6DF9 => {
                g.tick(12); g.a = g.read8(0xCEE9);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x71E5);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8);
                let v_r = g.cb_rl(g.b); g.b = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(16); g.push16(0x6E16); g.pc = 0x1132; return;
            }
            0x6E16 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x6E1B;
                if g.should_yield() { return; }
            }
            0x6E1B => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6DD8;
                    return;
                }
                g.tick(8);
                g.pc = 0x6E1F;
                if g.should_yield() { return; }
                continue;
            }
            0x6E1F => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6E3B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6E24;
                if g.should_yield() { return; }
                continue;
            }
            0x6E24 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x32);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6DD8;
                    return;
                }
                g.tick(8);
                g.pc = 0x6E2B;
                if g.should_yield() { return; }
                continue;
            }
            0x6E2B => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6E4E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6E30;
                if g.should_yield() { return; }
                continue;
            }
            0x6E30 => {
                g.tick(12); g.a = g.read8(0xCCD4);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6DD8;
                    return;
                }
                g.tick(8);
                g.pc = 0x6E36;
                if g.should_yield() { return; }
                continue;
            }
            0x6E36 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6E5E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6E3B;
                if g.should_yield() { return; }
                continue;
            }
            0x6E3B => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x32);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6F8A;
                    return;
                }
                g.tick(12);
                g.pc = 0x6E43;
                if g.should_yield() { return; }
                continue;
            }
            0x6E43 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCFB8);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x6DD8;
                    return;
                }
                g.tick(12);
                g.pc = 0x6E4C;
                if g.should_yield() { return; }
                continue;
            }
            0x6E4C => {
                g.tick(12);
                g.pc = 0x6E67;
                if g.should_yield() { return; }
                continue;
            }
            0x6E4E => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6F8A;
                    return;
                }
                g.tick(12);
                g.pc = 0x6E56;
                if g.should_yield() { return; }
                continue;
            }
            0x6E56 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6F8A;
                    return;
                }
                g.tick(12);
                g.pc = 0x6E5E;
                if g.should_yield() { return; }
                continue;
            }
            0x6E5E => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCFB8);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x6F8B;
                    return;
                }
                g.tick(12);
                g.pc = 0x6E67;
                if g.should_yield() { return; }
                continue;
            }
            0x6E67 => {
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD120, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEEA, g.a);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(16); g.push16(0x6E7D); g.pc = 0x139A; return;
            }
            0x6E7D => {
                g.tick(16); g.push16(0x6E80); g.pc = 0x3813; return;
            }
            0x6E80 => {
                g.tick(12); g.set_hl(0x6FFE);
                g.tick(16); g.push16(0x6E86); g.pc = 0x3C36; return;
            }
            0x6E86 => {
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x6E8B); g.pc = 0x372F; return;
            }
            0x6E8B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x0C14);
                g.tick(16); g.push16(0x6E97); g.pc = 0x1692; return;
            }
            0x6E97 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16); g.push16(0x6EA3); g.pc = 0x0082; return;
            }
            0x6EA3 => {
                g.tick(12); g.set_hl(0x5A70);
                g.tick(8); g.b = 0x17;
                g.tick(16); g.push16(0x6EAB); g.pc = 0x3E84; return;
            }
            0x6EAB => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x6FDF;
                    return;
                }
                g.tick(12);
                g.pc = 0x6EAE;
                if g.should_yield() { return; }
                continue;
            }
            0x6EAE => {
                g.tick(12); g.set_hl(0x6FEF);
                g.tick(16); g.push16(0x6EB4); g.pc = 0x3C36; return;
            }
            0x6EB4 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(12); g.write8(0xCF97, g.a);
                g.tick(12); g.write8(0xCEEA, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD0B5, g.a);
                g.tick(8); g.a = 0x3A;
                g.tick(12); g.write8(0xD0B6, g.a);
                g.tick(16); g.push16(0x6ECC); g.pc = 0x3762; return;
            }
            0x6ECC => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x6FF4);
                g.tick(16); g.push16(0x6ED3); g.pc = 0x3C46; return;
            }
            0x6ED3 => {
                g.tick(8); g.a = 0x89;
                g.tick(16); g.push16(0x6ED8); g.pc = 0x3736; return;
            }
            0x6ED8 => {
                g.tick(16); g.push16(0x6EDB); g.pc = 0x373E; return;
            }
            0x6EDB => {
                g.tick(8); g.c = 0x28;
                g.tick(16); g.push16(0x6EE0); g.pc = 0x372F; return;
            }
            0x6EE0 => {
                g.tick(16); g.push16(0x6EE3); g.pc = 0x16DD; return;
            }
            0x6EE3 => {
                g.tick(16); g.push16(0x6EE6); g.pc = 0x6FA8; return;
            }
            0x6EE6 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD0B4);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.a = 0x3A;
                g.tick(16); g.push16(0x6EF5); g.pc = 0x3EB4; return;
            }
            0x6EF5 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0x43DE);
                g.tick(12); g.set_bc(0x001C);
                g.tick(16); g.push16(0x6F02); g.pc = 0x3A74; return;
            }
            0x6F02 => {
                g.tick(12); g.set_de(0xD0B7);
                g.tick(16); g.push16(0x6F08); g.pc = 0x00B1; return;
            }
            0x6F08 => {
                g.tick(12); g.a = g.read8(0xD0B4);
                g.tick(12); g.write8(0xD0B7, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.set_hl(0xCFA7);
                g.tick(12); g.set_de(0xCFB9);
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x6F1D); g.pc = 0x392B; return;
            }
            0x6F1D => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD16A);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x6F29); g.pc = 0x3A74; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0e_6f29(g: &mut Gb) {
    loop {
        match g.pc {
            0x6F29 => {
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_bc(0x0022);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(12); g.set_hl(0xCFBA);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0xCF99);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(16); g.push16(0x6F4B); g.pc = 0x00B1; return;
            }
            0x6F4B => {
                g.tick(12); g.a = g.read8(0xD0B4);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(16); g.push16(0x6F58); g.pc = 0x700C; return;
            }
            0x6F58 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.a = 0x42;
                g.tick(16); g.push16(0x6F5E); g.pc = 0x3EB4; return;
            }
            0x6F5E => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x6F65); g.pc = 0x7003; return;
                }
                g.tick(12);
                g.pc = 0x6F65;
                if g.should_yield() { return; }
                continue;
            }
            0x6F65 => {
                g.tick(8); g.a = 0x3A;
                g.tick(16); g.push16(0x6F6A); g.pc = 0x3EB4; return;
            }
            0x6F6A => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(12); g.set_hl(0xD2F6);
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x6F78); g.pc = 0x71CC; return;
            }
            0x6F78 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12); g.set_hl(0xD309);
                g.tick(16); g.push16(0x6F7F); g.pc = 0x71CC; return;
            }
            0x6F7F => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xCF97);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(12);
                g.pc = 0x6F8B;
                if g.should_yield() { return; }
                continue;
            }
            0x6F8A => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x6F8B;
                if g.should_yield() { return; }
            }
            0x6F8B => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(16);
                g.pc = 0x6E1B;
                return;
            }
            0x6F8F => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x32);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6F9B;
                if g.should_yield() { return; }
                continue;
            }
            0x6F9B => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6FA0;
                if g.should_yield() { return; }
                continue;
            }
            0x6FA0 => {
                g.tick(12); g.a = g.read8(0xD120);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x6FA7); g.pc = 0x216B; return;
                }
                g.tick(12);
                g.pc = 0x6FA7;
                if g.should_yield() { return; }
                continue;
            }
            0x6FA7 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6FA8 => {
                g.tick(12); g.a = g.read8(0xD0B4);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD0B7);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(16); g.push16(0x6FB5); g.pc = 0x3762; return;
            }
            0x6FB5 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(12); g.set_hl(0xCD6D);
                g.tick(12); g.set_de(0xCF4A);
                g.pc = 0x6FBF;
                if g.should_yield() { return; }
            }
            0x6FBF => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6FC4;
                if g.should_yield() { return; }
                continue;
            }
            0x6FC4 => {
                g.tick(8); g.alu_cp(0x50);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6FBF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6FC8;
                if g.should_yield() { return; }
                continue;
            }
            0x6FC8 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_bc(0x000B);
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(16); g.push16(0x6FD4); g.pc = 0x3A74; return;
            }
            0x6FD4 => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x6FD8); g.pc = 0x3762; return;
            }
            0x6FD8 => {
                g.tick(12); g.set_hl(0xCD6D);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x6FDF => {
                g.tick(12); g.set_hl(0x6FF9);
                g.tick(16); g.push16(0x6FE5); g.pc = 0x3C36; return;
            }
            0x6FE5 => {
                g.tick(16); g.push16(0x6FE8); g.pc = 0x16DD; return;
            }
            0x6FE8 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x6FEC); g.pc = 0x7003; return;
            }
            0x6FEC => {
                g.tick(16);
                g.pc = 0x6DD8;
                return;
            }
            0x7003 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x32);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7009;
                if g.should_yield() { return; }
                continue;
            }
            0x7009 => {
                g.tick(16);
                g.pc = 0x2F83;
                return;
            }
            0x700C => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(16); g.push16(0x7015); g.pc = 0x71D1; return;
            }
            0x7015 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7072;
                    return;
                }
                g.tick(8);
                g.pc = 0x7019;
                if g.should_yield() { return; }
                continue;
            }
            0x7019 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD126);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7015;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7021;
                if g.should_yield() { return; }
                continue;
            }
            0x7021 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xCC49);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7034;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7028;
                if g.should_yield() { return; }
                continue;
            }
            0x7028 => {
                g.tick(12); g.set_hl(0xD172);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x7034); g.pc = 0x3A74; return;
            }
            0x7034 => {
                g.tick(8); g.b = 0x04;
                g.pc = 0x7036;
                if g.should_yield() { return; }
            }
            0x7036 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7072;
                    return;
                }
                g.tick(8);
                g.pc = 0x703A;
                if g.should_yield() { return; }
                continue;
            }
            0x703A => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7036;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x703D;
                if g.should_yield() { return; }
                continue;
            }
            0x703D => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xD0DF, g.a);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x7047); g.pc = 0x2F4D; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

