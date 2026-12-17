// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x03 (part 4).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_03_72f7(g: &mut Gb) {
    loop {
        match g.pc {
            0x72F7 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x72F9 => {
                g.tick(16); g.push16(0x72FC); g.pc = 0x3ED7; return;
            }
            0x72FC => {
                g.tick(8); g.b = 0x04;
                g.pc = 0x72FE;
                if g.should_yield() { return; }
            }
            0x72FE => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x731D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7302;
                if g.should_yield() { return; }
                continue;
            }
            0x7302 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0x4000);
                g.tick(12); g.set_bc(0x0006);
                g.tick(16); g.push16(0x730F); g.pc = 0x3A74; return;
            }
            0x730F => {
                g.tick(12); g.set_de(0xCD6D);
                g.tick(8); g.a = 0x0E;
                g.tick(16); g.push16(0x7317); g.pc = 0x009D; return;
            }
            0x7317 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xCD72);
                g.pc = 0x731D;
                if g.should_yield() { return; }
            }
            0x731D => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x72FE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7322;
                if g.should_yield() { return; }
                continue;
            }
            0x7322 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7323 => {
                g.tick(12); g.set_hl(0xD162);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x06);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x732B;
                if g.should_yield() { return; }
                continue;
            }
            0x732B => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(12); g.set_hl(0xD16A);
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x7344); g.pc = 0x3A74; return;
            }
            0x7344 => {
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(12); g.set_hl(0xCF97);
                g.tick(16); g.push16(0x734C); g.pc = 0x00B1; return;
            }
            0x734C => {
                g.tick(12); g.set_hl(0xD272);
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(16); g.push16(0x7356); g.pc = 0x3A6A; return;
            }
            0x7356 => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_hl(0xD9AB);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x7361); g.pc = 0x3A6A; return;
            }
            0x7361 => {
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x7367); g.pc = 0x00B1; return;
            }
            0x7367 => {
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(16); g.push16(0x7371); g.pc = 0x3A6A; return;
            }
            0x7371 => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_hl(0xD9ED);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x737C); g.pc = 0x3A6A; return;
            }
            0x737C => {
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x7382); g.pc = 0x00B1; return;
            }
            0x7382 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.a = 0x3A;
                g.tick(16); g.push16(0x738D); g.pc = 0x3EB4; return;
            }
            0x738D => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(12); g.set_hl(0xD2F6);
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x739B); g.pc = 0x74EF; return;
            }
            0x739B => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12); g.set_hl(0xD309);
                g.tick(16); g.push16(0x73A2); g.pc = 0x74EF; return;
            }
            0x73A2 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x73A4 => {
                g.tick(12); g.a = g.read8(0xCF94);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x73BF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x73AA;
                if g.should_yield() { return; }
                continue;
            }
            0x73AA => {
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x73BF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x73AE;
                if g.should_yield() { return; }
                continue;
            }
            0x73AE => {
                g.tick(8); g.alu_cp(0x03);
                g.tick(12); g.set_hl(0xDA5E);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x73FB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x73B5;
                if g.should_yield() { return; }
                continue;
            }
            0x73B5 => {
                g.tick(12); g.set_hl(0xDA7F);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x14);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x73C9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x73BD;
                if g.should_yield() { return; }
                continue;
            }
            0x73BD => {
                g.tick(12);
                g.pc = 0x73C7;
                if g.should_yield() { return; }
                continue;
            }
            0x73BF => {
                g.tick(12); g.set_hl(0xD162);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x06);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x73C9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x73C7;
                if g.should_yield() { return; }
                continue;
            }
            0x73C7 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x73C9 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xCF94);
                g.tick(8); g.alu_cp(0x02);
                g.tick(12); g.a = g.read8(0xDA5E);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x73DC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x73D9;
                if g.should_yield() { return; }
                continue;
            }
            0x73D9 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.pc = 0x73DC;
                if g.should_yield() { return; }
            }
            0x73DC => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(12); g.a = g.read8(0xCF94);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0xD16A);
                g.tick(12); g.set_bc(0x002C);
                g.tick(12); g.a = g.read8(0xD162);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x73F7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x73EE;
                if g.should_yield() { return; }
                continue;
            }
            0x73EE => {
                g.tick(12); g.set_hl(0xDA95);
                g.tick(12); g.set_bc(0x0021);
                g.tick(12); g.a = g.read8(0xDA7F);
                g.pc = 0x73F7;
                if g.should_yield() { return; }
            }
            0x73F7 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(16); g.push16(0x73FB); g.pc = 0x3A74; return;
            }
            0x73FB => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(12); g.a = g.read8(0xCF94);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0xDA95);
                g.tick(12); g.set_bc(0x0021);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7417;
                    return;
                }
                g.tick(8);
                g.pc = 0x740A;
                if g.should_yield() { return; }
                continue;
            }
            0x740A => {
                g.tick(8); g.alu_cp(0x02);
                g.tick(12); g.set_hl(0xDA5E);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x741D;
                    return;
                }
                g.tick(8);
                g.pc = 0x7411;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_7411(g: &mut Gb) {
    loop {
        match g.pc {
            0x7411 => {
                g.tick(12); g.set_hl(0xD16A);
                g.tick(12); g.set_bc(0x002C);
                g.pc = 0x7417;
                if g.should_yield() { return; }
            }
            0x7417 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x741D); g.pc = 0x3A74; return;
            }
            0x741D => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_bc(0x0021);
                g.tick(16); g.push16(0x7425); g.pc = 0x00B1; return;
            }
            0x7425 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xCF94);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x743A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x742D;
                if g.should_yield() { return; }
                continue;
            }
            0x742D => {
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x743A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7431;
                if g.should_yield() { return; }
                continue;
            }
            0x7431 => {
                g.tick(12); g.set_bc(0x0021);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.pc = 0x743A;
                if g.should_yield() { return; }
            }
            0x743A => {
                g.tick(12); g.a = g.read8(0xCF94);
                g.tick(8); g.alu_cp(0x03);
                g.tick(12); g.set_de(0xDA53);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7459;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7444;
                if g.should_yield() { return; }
                continue;
            }
            0x7444 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0xD272);
                g.tick(12); g.a = g.read8(0xD162);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7453;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x744D;
                if g.should_yield() { return; }
                continue;
            }
            0x744D => {
                g.tick(12); g.set_hl(0xDD29);
                g.tick(12); g.a = g.read8(0xDA7F);
                g.pc = 0x7453;
                if g.should_yield() { return; }
            }
            0x7453 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(16); g.push16(0x7457); g.pc = 0x3A6A; return;
            }
            0x7457 => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.pc = 0x7459;
                if g.should_yield() { return; }
            }
            0x7459 => {
                g.tick(12); g.set_hl(0xDD29);
                g.tick(12); g.a = g.read8(0xCF94);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x746C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7462;
                if g.should_yield() { return; }
                continue;
            }
            0x7462 => {
                g.tick(12); g.set_hl(0xDA53);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7472;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7469;
                if g.should_yield() { return; }
                continue;
            }
            0x7469 => {
                g.tick(12); g.set_hl(0xD272);
                g.pc = 0x746C;
                if g.should_yield() { return; }
            }
            0x746C => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x7472); g.pc = 0x3A6A; return;
            }
            0x7472 => {
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x7478); g.pc = 0x00B1; return;
            }
            0x7478 => {
                g.tick(12); g.a = g.read8(0xCF94);
                g.tick(8); g.alu_cp(0x03);
                g.tick(12); g.set_de(0xDA48);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7497;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7482;
                if g.should_yield() { return; }
                continue;
            }
            0x7482 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(12); g.a = g.read8(0xD162);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7491;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x748B;
                if g.should_yield() { return; }
                continue;
            }
            0x748B => {
                g.tick(12); g.set_hl(0xDE05);
                g.tick(12); g.a = g.read8(0xDA7F);
                g.pc = 0x7491;
                if g.should_yield() { return; }
            }
            0x7491 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(16); g.push16(0x7495); g.pc = 0x3A6A; return;
            }
            0x7495 => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.pc = 0x7497;
                if g.should_yield() { return; }
            }
            0x7497 => {
                g.tick(12); g.set_hl(0xDE05);
                g.tick(12); g.a = g.read8(0xCF94);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x74AA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x74A0;
                if g.should_yield() { return; }
                continue;
            }
            0x74A0 => {
                g.tick(12); g.set_hl(0xDA48);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x74B0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x74A7;
                if g.should_yield() { return; }
                continue;
            }
            0x74A7 => {
                g.tick(12); g.set_hl(0xD2B4);
                g.pc = 0x74AA;
                if g.should_yield() { return; }
            }
            0x74AA => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x74B0); g.pc = 0x3A6A; return;
            }
            0x74B0 => {
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x74B6); g.pc = 0x00B1; return;
            }
            0x74B6 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xCF94);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x74EA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x74BE;
                if g.should_yield() { return; }
                continue;
            }
            0x74BE => {
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x74EA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x74C2;
                if g.should_yield() { return; }
                continue;
            }
            0x74C2 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8); g.alu_add(0x02);
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(16); g.push16(0x74CD); g.pc = 0x1132; return;
            }
            0x74CD => {
                g.tick(8); g.b = 0x16;
                g.tick(12); g.set_hl(0x4D99);
                g.tick(16); g.push16(0x74D5); g.pc = 0x3E84; return;
            }
            0x74D5 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0021);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_bc(0xFFEE);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x74EA); g.pc = 0x392B; return;
            }
            0x74EA => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x74EC => {
                g.tick(16); g.push16(0x74EF); g.pc = 0x3ED7; return;
            }
            0x74EF => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.alu_and(0x07);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7503;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7502;
                if g.should_yield() { return; }
                continue;
            }
            0x7502 => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x7503;
                if g.should_yield() { return; }
            }
            0x7503 => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(8); g.d = 0x01;
                g.pc = 0x7506;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_7506(g: &mut Gb) {
    loop {
        match g.pc {
            0x7506 => {
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x750D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7509;
                if g.should_yield() { return; }
                continue;
            }
            0x7509 => {
                g.tick(8);
                let v_r = g.cb_sla(g.d); g.d = v_r;
                g.tick(12);
                g.pc = 0x7506;
                if g.should_yield() { return; }
                continue;
            }
            0x750D => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x751B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7511;
                if g.should_yield() { return; }
                continue;
            }
            0x7511 => {
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7523;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7515;
                if g.should_yield() { return; }
                continue;
            }
            0x7515 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x7526;
                if g.should_yield() { return; }
                continue;
            }
            0x751B => {
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_xor(0xFF);
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x7526;
                if g.should_yield() { return; }
                continue;
            }
            0x7523 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.pc = 0x7526;
                if g.should_yield() { return; }
            }
            0x7526 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x752B => {
                g.tick(12); g.set_hl(0xD163);
                g.tick(12); g.set_de(0xD16B);
                g.pc = 0x7531;
                if g.should_yield() { return; }
            }
            0x7531 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x758C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7536;
                if g.should_yield() { return; }
                continue;
            }
            0x7536 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0x0003);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.push16(g.de());
                g.tick(8); g.b = 0x04;
                g.pc = 0x7541;
                if g.should_yield() { return; }
            }
            0x7541 => {
                g.tick(12); g.set_hl(0x0007);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7571;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7549;
                if g.should_yield() { return; }
                continue;
            }
            0x7549 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0x001C);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0x4000);
                g.tick(12); g.set_bc(0x0006);
                g.tick(16); g.push16(0x755A); g.pc = 0x3A74; return;
            }
            0x755A => {
                g.tick(12); g.set_de(0xCD6D);
                g.tick(8); g.a = 0x0E;
                g.tick(16); g.push16(0x7562); g.pc = 0x009D; return;
            }
            0x7562 => {
                g.tick(12); g.a = g.read8(0xCD72);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0xC0);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.pc = 0x7571;
                if g.should_yield() { return; }
            }
            0x7571 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7541;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7574;
                if g.should_yield() { return; }
                continue;
            }
            0x7574 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.set_hl(0x0021);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x002C);
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x7531;
                if g.should_yield() { return; }
                continue;
            }
            0x758C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x7597;
                if g.should_yield() { return; }
            }
            0x7597 => {
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x759B); g.pc = 0x654A; return;
            }
            0x759B => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12); g.set_hl(0xCF91);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7597;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x75A3;
                if g.should_yield() { return; }
                continue;
            }
            0x75A3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x75A4 => {
                g.tick(16); g.push16(0x75A7); g.pc = 0x3ED7; return;
            }
            0x75A7 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFA5, g.a);
                g.tick(8); g.write8(0xFFA6, g.a);
                g.tick(8); g.write8(0xFFA7, g.a);
                g.tick(8); g.d = 0x01;
                g.pc = 0x75B0;
                if g.should_yield() { return; }
            }
            0x75B0 => {
                g.tick(8); g.a = g.read8(0xFFA2);
                g.tick(8); g.alu_and(0xF0);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x75E1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x75B6;
                if g.should_yield() { return; }
                continue;
            }
            0x75B6 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.a = g.read8(0xFFA2);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0xF0);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFA3);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFFA3, g.a);
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(8); g.write8(0xFFA2, g.a);
                g.tick(8); g.a = g.read8(0xFFA3);
                g.tick(8); g.alu_and(0xF0);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFA4);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFFA4, g.a);
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(8); g.write8(0xFFA3, g.a);
                g.tick(8); g.a = g.read8(0xFFA4);
                g.tick(8); g.alu_and(0xF0);
                g.tick(8); g.write8(0xFFA4, g.a);
                g.tick(12);
                g.pc = 0x75B0;
                if g.should_yield() { return; }
                continue;
            }
            0x75E1 => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x75E6); g.pc = 0x7686; return;
            }
            0x75E6 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0xF0);
                g.tick(8); g.write8(0xFFA5, g.a);
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7642;
                    return;
                }
                g.tick(8);
                g.pc = 0x75F1;
                if g.should_yield() { return; }
                continue;
            }
            0x75F1 => {
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x75F5); g.pc = 0x765D; return;
            }
            0x75F5 => {
                g.tick(16); g.push16(0x75F8); g.pc = 0x7686; return;
            }
            0x75F8 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.a = g.read8(0xFFA5);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(8); g.write8(0xFFA5, g.a);
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7642;
                    return;
                }
                g.tick(8);
                g.pc = 0x7601;
                if g.should_yield() { return; }
                continue;
            }
            0x7601 => {
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x7605); g.pc = 0x765D; return;
            }
            0x7605 => {
                g.tick(16); g.push16(0x7608); g.pc = 0x7686; return;
            }
            0x7608 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0xF0);
                g.tick(8); g.write8(0xFFA6, g.a);
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7642;
                    return;
                }
                g.tick(8);
                g.pc = 0x7613;
                if g.should_yield() { return; }
                continue;
            }
            0x7613 => {
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x7617); g.pc = 0x765D; return;
            }
            0x7617 => {
                g.tick(16); g.push16(0x761A); g.pc = 0x7686; return;
            }
            0x761A => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.a = g.read8(0xFFA6);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(8); g.write8(0xFFA6, g.a);
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7642;
                    return;
                }
                g.tick(8);
                g.pc = 0x7623;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_7623(g: &mut Gb) {
    loop {
        match g.pc {
            0x7623 => {
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x7627); g.pc = 0x765D; return;
            }
            0x7627 => {
                g.tick(16); g.push16(0x762A); g.pc = 0x7686; return;
            }
            0x762A => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0xF0);
                g.tick(8); g.write8(0xFFA7, g.a);
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7642;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7635;
                if g.should_yield() { return; }
                continue;
            }
            0x7635 => {
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x7639); g.pc = 0x765D; return;
            }
            0x7639 => {
                g.tick(16); g.push16(0x763C); g.pc = 0x7686; return;
            }
            0x763C => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.a = g.read8(0xFFA7);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(8); g.write8(0xFFA7, g.a);
                g.pc = 0x7642;
                if g.should_yield() { return; }
            }
            0x7642 => {
                g.tick(8); g.a = g.read8(0xFFA5);
                g.tick(8); g.write8(0xFFA2, g.a);
                g.tick(8); g.a = g.read8(0xFFA6);
                g.tick(8); g.write8(0xFFA3, g.a);
                g.tick(8); g.a = g.read8(0xFFA7);
                g.tick(8); g.write8(0xFFA4, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.a = 0x06;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7654;
                if g.should_yield() { return; }
                continue;
            }
            0x7654 => {
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x7658); g.pc = 0x765D; return;
            }
            0x7658 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7654;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x765C;
                if g.should_yield() { return; }
                continue;
            }
            0x765C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x765D => {
                g.tick(8); g.a = g.read8(0xFFA4);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFA3);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFFA3, g.a);
                g.tick(8); g.alu_and(0xF0);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(8); g.write8(0xFFA4, g.a);
                g.tick(8); g.a = g.read8(0xFFA3);
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFA2);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFFA2, g.a);
                g.tick(8); g.alu_and(0xF0);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(8); g.write8(0xFFA3, g.a);
                g.tick(8); g.a = g.read8(0xFFA2);
                g.tick(8); g.alu_and(0x0F);
                g.tick(8); g.write8(0xFFA2, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7686 => {
                g.tick(12); g.set_bc(0x0003);
                g.pc = 0x7689;
                if g.should_yield() { return; }
            }
            0x7689 => {
                g.tick(12); g.set_de(0xFF9F);
                g.tick(12); g.set_hl(0xFFA2);
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x7693); g.pc = 0x3A7B; return;
            }
            0x7693 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7695;
                if g.should_yield() { return; }
                continue;
            }
            0x7695 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12); g.set_de(0xFFA1);
                g.tick(12); g.set_hl(0xFFA4);
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x76A0); g.pc = 0x76BF; return;
            }
            0x76A0 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12);
                g.pc = 0x7689;
                if g.should_yield() { return; }
                continue;
            }
            0x76A3 => {
                g.tick(16); g.push16(0x76A6); g.pc = 0x3ED7; return;
            }
            0x76A6 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.pc = 0x76A8;
                if g.should_yield() { return; }
            }
            0x76A8 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); g.op_daa();
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x76A8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x76B1;
                if g.should_yield() { return; }
                continue;
            }
            0x76B1 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x76BB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x76B3;
                if g.should_yield() { return; }
                continue;
            }
            0x76B3 => {
                g.tick(8); g.a = 0x99;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.pc = 0x76B6;
                if g.should_yield() { return; }
            }
            0x76B6 => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x76B6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x76BB;
                if g.should_yield() { return; }
                continue;
            }
            0x76BB => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x76BC => {
                g.tick(16); g.push16(0x76BF); g.pc = 0x3ED7; return;
            }
            0x76BF => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.pc = 0x76C1;
                if g.should_yield() { return; }
            }
            0x76C1 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sbc(v_t);
                g.tick(4); g.op_daa();
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x76C1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x76CA;
                if g.should_yield() { return; }
                continue;
            }
            0x76CA => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x76D5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x76CC;
                if g.should_yield() { return; }
                continue;
            }
            0x76CC => {
                g.tick(8); g.a = 0x00;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.pc = 0x76CF;
                if g.should_yield() { return; }
            }
            0x76CF => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x76CF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x76D4;
                if g.should_yield() { return; }
                continue;
            }
            0x76D4 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.pc = 0x76D5;
                if g.should_yield() { return; }
            }
            0x76D5 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x76D6 => {
                g.tick(16); g.push16(0x76D9); g.pc = 0x3E6D; return;
            }
            0x76D9 => {
                g.tick(8); g.a = g.read8(0xFFD4);
                g.tick(12); g.write8(0xD358, g.a);
                g.tick(16); g.push16(0x76E1); g.pc = 0x3E6D; return;
            }
            0x76E1 => {
                g.tick(8); g.a = g.read8(0xFFD3);
                g.tick(12); g.write8(0xD359, g.a);
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xD71A, g.a);
                g.tick(8); g.a = 0x5A;
                g.tick(12); g.write8(0xD46F, g.a);
                g.tick(8); g.a = 0x80;
                g.tick(12); g.write8(0xD470, g.a);
                g.tick(12); g.set_hl(0xD162);
                g.tick(16); g.push16(0x76FB); g.pc = 0x7730; return;
            }
            0x76FB => {
                g.tick(12); g.set_hl(0xDA7F);
                g.tick(16); g.push16(0x7701); g.pc = 0x7730; return;
            }
            0x7701 => {
                g.tick(12); g.set_hl(0xD31C);
                g.tick(16); g.push16(0x7707); g.pc = 0x7730; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_7707(g: &mut Gb) {
    loop {
        match g.pc {
            0x7707 => {
                g.tick(12); g.set_hl(0xD539);
                g.tick(16); g.push16(0x770D); g.pc = 0x7730; return;
            }
            0x770D => {
                g.tick(12); g.set_hl(0xD347);
                g.tick(8); g.a = 0x30;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(12); g.set_hl(0xD355);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD5A3);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD5EF);
                g.tick(12); g.set_bc(0x00C8);
                g.tick(16); g.push16(0x772D); g.pc = 0x166E; return;
            }
            0x772D => {
                g.tick(16);
                g.pc = 0x6FF1;
                return;
            }
            0x7730 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7735 => {
                g.tick(16); g.push16(0x7738); g.pc = 0x3ED7; return;
            }
            0x7738 => {
                g.tick(12); g.set_hl(0xD31C);
                g.pc = 0x773B;
                if g.should_yield() { return; }
            }
            0x773B => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7747;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7741;
                if g.should_yield() { return; }
                continue;
            }
            0x7741 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x773B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7744;
                if g.should_yield() { return; }
                continue;
            }
            0x7744 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7747 => {
                g.tick(8); g.b = 0x00;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x774A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xFF97);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCC97);
                g.tick(12); g.set_de(0x0000);
                g.pc = 0x7758;
                if g.should_yield() { return; }
            }
            0x7758 => {
                g.tick(8); g.a = g.read8(0xFF99);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF95);
                g.tick(16); g.push16(0x7760); g.pc = 0x3636; return;
            }
            0x7760 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x776A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7764;
                if g.should_yield() { return; }
                continue;
            }
            0x7764 => {
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(8);
                g.a = g.a | 0x01;
                g.tick(8); g.write8(0xFF98, g.a);
                g.pc = 0x776A;
                if g.should_yield() { return; }
            }
            0x776A => {
                g.tick(8); g.a = g.read8(0xFF9A);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(16); g.push16(0x7772); g.pc = 0x3636; return;
            }
            0x7772 => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x777C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7776;
                if g.should_yield() { return; }
                continue;
            }
            0x7776 => {
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(8);
                g.a = g.a | 0x02;
                g.tick(8); g.write8(0xFF98, g.a);
                g.pc = 0x777C;
                if g.should_yield() { return; }
            }
            0x777C => {
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x77B6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7782;
                if g.should_yield() { return; }
                continue;
            }
            0x7782 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x779A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7786;
                if g.should_yield() { return; }
                continue;
            }
            0x7786 => {
                g.tick(8); g.a = g.read8(0xFF9D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7790;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x778C;
                if g.should_yield() { return; }
                continue;
            }
            0x778C => {
                g.tick(8); g.d = 0xC0;
                g.tick(12);
                g.pc = 0x7792;
                if g.should_yield() { return; }
                continue;
            }
            0x7790 => {
                g.tick(8); g.d = 0x80;
                g.pc = 0x7792;
                if g.should_yield() { return; }
            }
            0x7792 => {
                g.tick(8); g.a = g.read8(0xFF9A);
                g.tick(8); g.alu_add(0x01);
                g.tick(8); g.write8(0xFF9A, g.a);
                g.tick(12);
                g.pc = 0x77AC;
                if g.should_yield() { return; }
                continue;
            }
            0x779A => {
                g.tick(8); g.a = g.read8(0xFF9D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x77A4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x77A0;
                if g.should_yield() { return; }
                continue;
            }
            0x77A0 => {
                g.tick(8); g.d = 0x00;
                g.tick(12);
                g.pc = 0x77A6;
                if g.should_yield() { return; }
                continue;
            }
            0x77A4 => {
                g.tick(8); g.d = 0x40;
                g.pc = 0x77A6;
                if g.should_yield() { return; }
            }
            0x77A6 => {
                g.tick(8); g.a = g.read8(0xFF99);
                g.tick(8); g.alu_add(0x01);
                g.tick(8); g.write8(0xFF99, g.a);
                g.pc = 0x77AC;
                if g.should_yield() { return; }
            }
            0x77AC => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(16);
                g.pc = 0x7758;
                if g.should_yield() { return; }
                continue;
            }
            0x77B6 => {
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x77B9 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF9D, g.a);
                g.tick(12); g.a = g.read8(0xC104);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xC106);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0xC100);
                g.tick(8); g.a = g.read8(0xFF95);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x77D0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x77CF;
                if g.should_yield() { return; }
                continue;
            }
            0x77CF => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x77D0;
                if g.should_yield() { return; }
            }
            0x77D0 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(16); g.push16(0x77D6); g.pc = 0x3636; return;
            }
            0x77D6 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x77E3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x77D8;
                if g.should_yield() { return; }
                continue;
            }
            0x77D8 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xFF9D);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(0, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x77EC;
                if g.should_yield() { return; }
                continue;
            }
            0x77E3 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xFF9D);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(0, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x77EC;
                if g.should_yield() { return; }
            }
            0x77EC => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xFFE5);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x10;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(16); g.push16(0x77F7); g.pc = 0x366E; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_77f7(g: &mut Gb) {
    loop {
        match g.pc {
            0x77F7 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF95, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(16); g.push16(0x7801); g.pc = 0x3636; return;
            }
            0x7801 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x780E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7803;
                if g.should_yield() { return; }
                continue;
            }
            0x7803 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xFF9D);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(1, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x7817;
                if g.should_yield() { return; }
                continue;
            }
            0x780E => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xFF9D);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(1, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x7817;
                if g.should_yield() { return; }
            }
            0x7817 => {
                g.tick(8); g.write8(0xFFE5, g.a);
                g.tick(8); g.a = 0x10;
                g.tick(8); g.write8(0xFFE6, g.a);
                g.tick(16); g.push16(0x7820); g.pc = 0x366E; return;
            }
            0x7820 => {
                g.tick(8); g.a = g.read8(0xFFE7);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.a = g.read8(0xFF9B);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7828;
                if g.should_yield() { return; }
                continue;
            }
            0x7828 => {
                g.tick(8); g.a = g.read8(0xFF9D);
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.write8(0xFF9D, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7830 => {
                g.tick(8); g.a = g.read8(0xFF95);
                g.tick(12); g.write8(0xCD37, g.a);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_de(0xCCD3);
                g.tick(12); g.set_hl(0xCC97);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7841;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7840;
                if g.should_yield() { return; }
                continue;
            }
            0x7840 => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x7841;
                if g.should_yield() { return; }
            }
            0x7841 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(16); g.push16(0x7845); g.pc = 0x784F; return;
            }
            0x7845 => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFF95);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF95, g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7841;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x784E;
                if g.should_yield() { return; }
                continue;
            }
            0x784E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x784F => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0x7862);
                g.pc = 0x7854;
                if g.should_yield() { return; }
            }
            0x7854 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7860;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7859;
                if g.should_yield() { return; }
                continue;
            }
            0x7859 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x785F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x785C;
                if g.should_yield() { return; }
                continue;
            }
            0x785C => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x7854;
                if g.should_yield() { return; }
                continue;
            }
            0x785F => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.pc = 0x7860;
                if g.should_yield() { return; }
            }
            0x7860 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x786C => {
                g.tick(16); g.push16(0x786F); g.pc = 0x3ED7; return;
            }
            0x786F => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xFF96);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x30);
                g.tick(16); g.push16(0x787E); g.pc = 0x38A5; return;
            }
            0x787E => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x789C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7882;
                if g.should_yield() { return; }
                continue;
            }
            0x7882 => {
                g.tick(8);
                let v_r = g.cb_srl(g.d); g.d = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.e); g.e = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.d); g.d = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.e); g.e = v_r;
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.write8(0xFF97, g.a);
                g.pc = 0x789C;
                if g.should_yield() { return; }
            }
            0x789C => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x78A4); g.pc = 0x38B2; return;
            }
            0x78A4 => {
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x78AA;
                if g.should_yield() { return; }
                continue;
            }
            0x78AA => {
                g.tick(8); g.e = 0x01;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x78AD => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCEEB);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x78BE); g.pc = 0x7967; return;
            }
            0x78BE => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12); g.write8(0xCEFE, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xCEFD, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(16); g.push16(0x78CB); g.pc = 0x7961; return;
            }
            0x78CB => {
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x78CC;
                if g.should_yield() { return; }
                continue;
            }
            0x78CC => {
                g.tick(8); g.a = 0xFF;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x78D2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x78D0;
                if g.should_yield() { return; }
                continue;
            }
            0x78D0 => {
                g.tick(8); g.a = 0x01;
                g.pc = 0x78D2;
                if g.should_yield() { return; }
            }
            0x78D2 => {
                g.tick(12); g.write8(0xCEEF, g.a);
                g.tick(16); g.push16(0x78D8); g.pc = 0x3ED7; return;
            }
            0x78D8 => {
                g.tick(12); g.a = g.read8(0xCEED);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xCEEE);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.pc = 0x78E0;
                if g.should_yield() { return; }
            }
            0x78E0 => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.a = g.read8(0xCEEB);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xCEEC);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16); g.push16(0x78EC); g.pc = 0x7961; return;
            }
            0x78EC => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7926;
                    return;
                }
                g.tick(8);
                g.pc = 0x78EE;
                if g.should_yield() { return; }
                continue;
            }
            0x78EE => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7900;
                    return;
                }
                g.tick(8);
                g.pc = 0x78F0;
                if g.should_yield() { return; }
                continue;
            }
            0x78F0 => {
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xCEED, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCEEE, g.a);
                g.tick(16); g.push16(0x78FC); g.pc = 0x79BE; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_78fc(g: &mut Gb) {
    loop {
        match g.pc {
            0x78FC => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(12);
                g.pc = 0x790E;
                if g.should_yield() { return; }
                continue;
            }
            0x7900 => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xCEED, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCEEE, g.a);
                g.tick(16); g.push16(0x790C); g.pc = 0x79BE; return;
            }
            0x790C => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.pc = 0x790E;
                if g.should_yield() { return; }
            }
            0x790E => {
                g.tick(16); g.push16(0x7911); g.pc = 0x7985; return;
            }
            0x7911 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7917;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7914;
                if g.should_yield() { return; }
                continue;
            }
            0x7914 => {
                g.tick(16); g.push16(0x7917); g.pc = 0x7941; return;
            }
            0x7917 => {
                g.tick(12); g.a = g.read8(0xCEED);
                g.tick(12); g.write8(0xCEEB, g.a);
                g.tick(12); g.a = g.read8(0xCEEE);
                g.tick(12); g.write8(0xCEEC, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12);
                g.pc = 0x78E0;
                return;
            }
            0x7926 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12); g.write8(0xCEEB, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xCEEC, g.a);
                g.tick(4); let v_t = g.e; g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7936;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7932;
                if g.should_yield() { return; }
                continue;
            }
            0x7932 => {
                g.tick(16); g.push16(0x7935); g.pc = 0x79BE; return;
            }
            0x7935 => {
                g.tick(4); let v_t = g.e; g.d = v_t;
                g.pc = 0x7936;
                if g.should_yield() { return; }
            }
            0x7936 => {
                g.tick(16); g.push16(0x7939); g.pc = 0x7985; return;
            }
            0x7939 => {
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x793E); g.pc = 0x7941; return;
            }
            0x793E => {
                g.tick(16);
                g.pc = 0x3DDB;
                return;
            }
            0x7941 => {
                g.tick(8); g.push16(g.hl());
                g.pc = 0x7942;
                if g.should_yield() { return; }
            }
            0x7942 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.d = 0x06;
                g.tick(16); g.push16(0x7949); g.pc = 0x10F8; return;
            }
            0x7949 => {
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x794E); g.pc = 0x372F; return;
            }
            0x794E => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.a = g.read8(0xCEEF);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(8); g.alu_cp(0x31);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x795E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7957;
                if g.should_yield() { return; }
                continue;
            }
            0x7957 => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7942;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x795C;
                if g.should_yield() { return; }
                continue;
            }
            0x795C => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x795E => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7961 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7964;
                if g.should_yield() { return; }
                continue;
            }
            0x7964 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7967 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7974;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x796B;
                if g.should_yield() { return; }
                continue;
            }
            0x796B => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x797B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x796D;
                if g.should_yield() { return; }
                continue;
            }
            0x796D => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7974 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x797B => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7974;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x797F;
                if g.should_yield() { return; }
                continue;
            }
            0x797F => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x796D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7981;
                if g.should_yield() { return; }
                continue;
            }
            0x7981 => {
                g.tick(12); g.set_de(0x0000);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7985 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.a = g.read8(0xCF93);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x79BB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x798D;
                if g.should_yield() { return; }
                continue;
            }
            0x798D => {
                g.tick(12); g.a = g.read8(0xCEEB);
                g.tick(12); g.write8(0xCEF1, g.a);
                g.tick(12); g.a = g.read8(0xCEEC);
                g.tick(12); g.write8(0xCEF0, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_de(0x0015);
                g.tick(8); g.a = g.read8(0xFFFA);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x79A6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x79A3;
                if g.should_yield() { return; }
                continue;
            }
            0x79A3 => {
                g.tick(12); g.set_de(0x0009);
                g.pc = 0x79A6;
                if g.should_yield() { return; }
            }
            0x79A6 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = 0x7F;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0xCEF0);
                g.tick(12); g.set_bc(0x0203);
                g.tick(16); g.push16(0x79B7); g.pc = 0x3C5B; return;
            }
            0x79B7 => {
                g.tick(16); g.push16(0x79BA); g.pc = 0x1E64; return;
            }
            0x79BA => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x79BB;
                if g.should_yield() { return; }
            }
            0x79BB => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_79be(g: &mut Gb) {
    loop {
        match g.pc {
            0x79BE => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCEE9);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x79D2); g.pc = 0x786F; return;
            }
            0x79D2 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x79D9); g.pc = 0x786F; return;
            }
            0x79D9 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.e; g.d = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x79DE => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A0D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x79E5;
                if g.should_yield() { return; }
                continue;
            }
            0x79E5 => {
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xC434);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0x7A19);
                g.pc = 0x79F0;
                if g.should_yield() { return; }
            }
            0x79F0 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A0D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x79F5;
                if g.should_yield() { return; }
                continue;
            }
            0x79F5 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A09;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x79F8;
                if g.should_yield() { return; }
                continue;
            }
            0x79F8 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A0A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x79FC;
                if g.should_yield() { return; }
                continue;
            }
            0x79FC => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x7A01); g.pc = 0x3C29; return;
            }
            0x7A01 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x7A05); g.pc = 0x3F3A; return;
            }
            0x7A05 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7A09 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x7A0A;
                if g.should_yield() { return; }
            }
            0x7A0A => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x79F0;
                if g.should_yield() { return; }
                continue;
            }
            0x7A0D => {
                g.tick(8); g.a = 0xFF;
                g.pc = 0x7A0F;
                if g.should_yield() { return; }
            }
            0x7A0F => {
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(8); g.b = 0x14;
                g.tick(12); g.set_hl(0x65D8);
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

