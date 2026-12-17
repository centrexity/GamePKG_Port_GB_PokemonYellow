// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x0E (part 2).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_0e_7047(g: &mut Gb) {
    loop {
        match g.pc {
            0x7047 => {
                g.tick(16); g.push16(0x704A); g.pc = 0x3813; return;
            }
            0x704A => {
                g.tick(8); g.a = 0x1B;
                g.tick(16); g.push16(0x704F); g.pc = 0x3EB4; return;
            }
            0x704F => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7072;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7053;
                if g.should_yield() { return; }
                continue;
            }
            0x7053 => {
                g.tick(12); g.set_hl(0x4E18);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x705B); g.pc = 0x3E84; return;
            }
            0x705B => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7072;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x705D;
                if g.should_yield() { return; }
                continue;
            }
            0x705D => {
                g.tick(12); g.a = g.read8(0xD0DF);
                g.tick(8); g.alu_cp(0x55);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7068;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7064;
                if g.should_yield() { return; }
                continue;
            }
            0x7064 => {
                g.tick(8); g.alu_cp(0x57);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7072;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7068;
                if g.should_yield() { return; }
                continue;
            }
            0x7068 => {
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD49B, g.a);
                g.tick(8); g.a = 0x85;
                g.tick(12); g.write8(0xD470, g.a);
                g.pc = 0x7072;
                if g.should_yield() { return; }
            }
            0x7072 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x710F => {
                g.tick(8); g.c = 0x00;
                g.pc = 0x7111;
                if g.should_yield() { return; }
            }
            0x7111 => {
                g.tick(12); g.set_hl(0x71E5);
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.pc = 0x711B;
                if g.should_yield() { return; }
            }
            0x711B => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7130;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x711F;
                if g.should_yield() { return; }
                continue;
            }
            0x711F => {
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7124;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7123;
                if g.should_yield() { return; }
                continue;
            }
            0x7123 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x7124;
                if g.should_yield() { return; }
            }
            0x7124 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7138;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x712B;
                if g.should_yield() { return; }
                continue;
            }
            0x712B => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x711B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7130;
                if g.should_yield() { return; }
                continue;
            }
            0x7130 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0xBE);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7111;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7136;
                if g.should_yield() { return; }
                continue;
            }
            0x7136 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7138 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x713F => {
                g.tick(16); g.push16(0x7142); g.pc = 0x3ED7; return;
            }
            0x7142 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x7148); g.pc = 0x71D1; return;
            }
            0x7148 => {
                g.tick(12);
                g.pc = 0x714C;
                if g.should_yield() { return; }
                continue;
            }
            0x714A => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.pc = 0x714B;
                if g.should_yield() { return; }
            }
            0x714B => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x714C;
                if g.should_yield() { return; }
            }
            0x714C => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x71BF;
                    return;
                }
                g.tick(12);
                g.pc = 0x7151;
                if g.should_yield() { return; }
                continue;
            }
            0x7151 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD126);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x71BF;
                    return;
                }
                g.tick(12);
                g.pc = 0x7159;
                if g.should_yield() { return; }
                continue;
            }
            0x7159 => {
                g.tick(12); g.a = g.read8(0xCEE9);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7165;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x715F;
                if g.should_yield() { return; }
                continue;
            }
            0x715F => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x714B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7165;
                if g.should_yield() { return; }
                continue;
            }
            0x7165 => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.c = 0x04;
                g.pc = 0x7168;
                if g.should_yield() { return; }
            }
            0x7168 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x714A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x716D;
                if g.should_yield() { return; }
                continue;
            }
            0x716D => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7168;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7170;
                if g.should_yield() { return; }
                continue;
            }
            0x7170 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.push16(g.de());
                g.tick(8); g.c = 0x04;
                g.pc = 0x7174;
                if g.should_yield() { return; }
            }
            0x7174 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7196;
                    return;
                }
                g.tick(8);
                g.pc = 0x7178;
                if g.should_yield() { return; }
                continue;
            }
            0x7178 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7174;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x717C;
                if g.should_yield() { return; }
                continue;
            }
            0x717C => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(16); g.push16(0x7184); g.pc = 0x71C3; return;
            }
            0x7184 => {
                g.tick(12); g.a = g.read8(0xCEE9);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7195;
                    return;
                }
                g.tick(8);
                g.pc = 0x718A;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0e_718a(g: &mut Gb) {
    loop {
        match g.pc {
            0x718A => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_bc(0x0012);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(16); g.push16(0x7194); g.pc = 0x71C3; return;
            }
            0x7194 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.pc = 0x7195;
                if g.should_yield() { return; }
            }
            0x7195 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x7196;
                if g.should_yield() { return; }
            }
            0x7196 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.a = g.read8(0xCEE9);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x714A;
                    return;
                }
                g.tick(8);
                g.pc = 0x719E;
                if g.should_yield() { return; }
                continue;
            }
            0x719E => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.set_hl(0x0015);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0x4000);
                g.tick(12); g.set_bc(0x0006);
                g.tick(16); g.push16(0x71AF); g.pc = 0x3A74; return;
            }
            0x71AF => {
                g.tick(12); g.set_de(0xCEE9);
                g.tick(8); g.a = 0x0E;
                g.tick(16); g.push16(0x71B7); g.pc = 0x009D; return;
            }
            0x71B7 => {
                g.tick(12); g.a = g.read8(0xCEEE);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x714A;
                return;
            }
            0x71BF => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x71C3 => {
                g.tick(8); g.c = 0x03;
                g.pc = 0x71C5;
                if g.should_yield() { return; }
            }
            0x71C5 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x71C5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x71CB;
                if g.should_yield() { return; }
                continue;
            }
            0x71CB => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x71CC => {
                g.tick(8); g.a = 0x10;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x71D1 => {
                g.tick(12); g.set_hl(0x71E5);
                g.tick(8); g.b = 0x00;
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.pc = 0x71E0;
                if g.should_yield() { return; }
            }
            0x71E0 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x71E0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x71E4;
                if g.should_yield() { return; }
                continue;
            }
            0x71E4 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7D6A => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x7F03;
                if g.should_yield() { return; }
            }
            0x7F03 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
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

