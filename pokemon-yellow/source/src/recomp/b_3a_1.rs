// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x3A (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_3a_5a48(g: &mut Gb) {
    loop {
        match g.pc {
            0x5A48 => {
                g.tick(12); g.set_de(0xD157);
                g.tick(12); g.set_hl(0xC3FA);
                g.tick(16); g.push16(0x5A51); g.pc = 0x1723; return;
            }
            0x5A51 => {
                g.tick(12); g.set_de(0x5A84);
                g.tick(12); g.set_hl(0xC41A);
                g.tick(16); g.push16(0x5A5A); g.pc = 0x1723; return;
            }
            0x5A5A => {
                g.tick(12); g.set_de(0x5AC8);
                g.tick(12); g.set_hl(0xC4E9);
                g.tick(16); g.push16(0x5A63); g.pc = 0x1723; return;
            }
            0x5A63 => {
                g.tick(8); g.b = 0x08;
                g.tick(16); g.push16(0x5A68); g.pc = 0x3E05; return;
            }
            0x5A68 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x5A6F); g.pc = 0x3DDB; return;
            }
            0x5A6F => {
                g.tick(16); g.push16(0x5A72); g.pc = 0x3DE0; return;
            }
            0x5A72 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5AD3 => {
                g.tick(16); g.push16(0x5AD6); g.pc = 0x16DD; return;
            }
            0x5AD6 => {
                g.tick(12); g.set_hl(0xC4F4);
                g.tick(16); g.push16(0x5ADC); g.pc = 0x5BDF; return;
            }
            0x5ADC => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(16); g.push16(0x5AE2); g.pc = 0x5BEB; return;
            }
            0x5AE2 => {
                g.tick(12); g.set_hl(0xC3B3);
                g.tick(16); g.push16(0x5AE8); g.pc = 0x5BEB; return;
            }
            0x5AE8 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.set_hl(0xC4F4);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC507);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_de(0x5B3E);
                g.tick(12); g.set_hl(0xC3CE);
                g.tick(12); g.set_bc(0x0A0C);
                g.tick(16); g.push16(0x5AFE); g.pc = 0x525D; return;
            }
            0x5AFE => {
                g.tick(12); g.set_de(0x5BB6);
                g.tick(12); g.set_hl(0xC4A9);
                g.tick(12); g.set_bc(0x010B);
                g.tick(16); g.push16(0x5B0A); g.pc = 0x525D; return;
            }
            0x5B0A => {
                g.tick(12); g.set_de(0x5BD5);
                g.tick(12); g.set_hl(0xC4CE);
                g.tick(16); g.push16(0x5B13); g.pc = 0x1723; return;
            }
            0x5B13 => {
                g.tick(12); g.set_hl(0xC4D8);
                g.tick(12); g.set_de(0xDA40);
                g.tick(12); g.set_bc(0x4103);
                g.tick(16); g.push16(0x5B1F); g.pc = 0x3C5B; return;
            }
            0x5B1F => {
                g.tick(8); g.write8(g.hl(), 0x16);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.set_de(0xDA42);
                g.tick(12); g.set_bc(0x8102);
                g.tick(16); g.push16(0x5B2B); g.pc = 0x3C5B; return;
            }
            0x5B2B => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.alu_cp(0x97);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5B31;
                if g.should_yield() { return; }
                continue;
            }
            0x5B31 => {
                g.tick(12); g.set_de(0x5BC1);
                g.tick(12); g.set_hl(0xC3A2);
                g.tick(12); g.set_bc(0x0405);
                g.tick(16); g.push16(0x5B3D); g.pc = 0x525D; return;
            }
            0x5B3D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5BDF => {
                g.tick(8); g.c = 0x0A;
                g.pc = 0x5BE1;
                if g.should_yield() { return; }
            }
            0x5BE1 => {
                g.tick(8); g.write8(g.hl(), 0x02);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x01);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x5BE7;
                if g.should_yield() { return; }
            }
            0x5BE7 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BE1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BEA;
                if g.should_yield() { return; }
                continue;
            }
            0x5BEA => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5BEB => {
                g.tick(8); g.c = 0x09;
                g.tick(12); g.set_de(0x0014);
                g.pc = 0x5BF0;
                if g.should_yield() { return; }
            }
            0x5BF0 => {
                g.tick(8); g.write8(g.hl(), 0x04);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.write8(g.hl(), 0x03);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BF0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BF9;
                if g.should_yield() { return; }
                continue;
            }
            0x5BF9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5C24 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5C25;
                if g.should_yield() { return; }
                continue;
            }
            0x5C25 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5BE7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C27;
                if g.should_yield() { return; }
                continue;
            }
            0x5C27 => {
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4);
                g.tick(4); if !g.ime { g.ime_delay = 1; }
                g.tick(4);
                g.pc = 0x5C2F; if g.should_yield() { return; }
                g.tick(4); if !g.ime { g.ime_delay = 1; }
                g.tick(4);
                g.pc = 0x5C31; if g.should_yield() { return; }
                g.tick(16);
                g.pc = 0xDF00;
                return;
            }
            0x63EA => {
                g.tick(16); g.push16(0x63ED); g.pc = 0x3DD8; return;
            }
            0x63ED => {
                g.tick(16); g.push16(0x63F0); g.pc = 0x16DD; return;
            }
            0x63F0 => {
                g.tick(16); g.push16(0x63F3); g.pc = 0x36C3; return;
            }
            0x63F3 => {
                g.tick(12); g.set_de(0x6563);
                g.tick(12); g.set_hl(0x9710);
                g.tick(12); g.set_bc(0x3A01);
                g.tick(16); g.push16(0x63FF); g.pc = 0x1636; return;
            }
            0x63FF => {
                g.tick(12); g.set_de(0x656B);
                g.tick(12); g.set_hl(0x96E0);
                g.tick(12); g.set_bc(0x3A01);
                g.tick(16); g.push16(0x640B); g.pc = 0x1636; return;
            }
            0x640B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(16); g.push16(0x6415); g.pc = 0x1132; return;
            }
            0x6415 => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x1012);
                g.tick(16); g.push16(0x641E); g.pc = 0x16F0; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3a_641e(g: &mut Gb) {
    loop {
        match g.pc {
            0x641E => {
                g.tick(12); g.set_hl(0xC490);
                g.tick(12); g.set_bc(0x0412);
                g.tick(16); g.push16(0x6427); g.pc = 0x16F0; return;
            }
            0x6427 => {
                g.tick(12); g.set_hl(0xC46B);
                g.tick(16); g.push16(0x642D); g.pc = 0x1313; return;
            }
            0x642D => {
                g.tick(12); g.set_hl(0xC46A);
                g.tick(8); g.a = 0x6E;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x7F);
                g.tick(12); g.set_hl(0xC47E);
                g.tick(8); g.write8(g.hl(), 0x71);
                g.tick(12); g.set_hl(0xC480);
                g.tick(12); g.set_de(0xCFB9);
                g.tick(12); g.set_bc(0x0203);
                g.tick(16); g.push16(0x6446); g.pc = 0x3C5B; return;
            }
            0x6446 => {
                g.tick(12); g.a = g.read8(0xD0B7);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(16); g.push16(0x6455); g.pc = 0x6511; return;
            }
            0x6455 => {
                g.tick(12); g.set_hl(0xC3D0);
                g.tick(16); g.push16(0x645B); g.pc = 0x1723; return;
            }
            0x645B => {
                g.tick(16); g.push16(0x645E); g.pc = 0x2E93; return;
            }
            0x645E => {
                g.tick(12); g.set_hl(0xC3E5);
                g.tick(16); g.push16(0x6464); g.pc = 0x1723; return;
            }
            0x6464 => {
                g.tick(8); g.a = 0x3A;
                g.tick(16); g.push16(0x6469); g.pc = 0x3EB4; return;
            }
            0x6469 => {
                g.tick(12); g.set_hl(0xC442);
                g.tick(8); g.write8(g.hl(), 0x74);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0xF2);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.set_de(0xD11D);
                g.tick(12); g.set_bc(0x8103);
                g.tick(16); g.push16(0x647B); g.pc = 0x3C5B; return;
            }
            0x647B => {
                g.tick(12); g.set_hl(0xC3F8);
                g.tick(12); g.set_de(0x652F);
                g.tick(16); g.push16(0x6484); g.pc = 0x1723; return;
            }
            0x6484 => {
                g.tick(12); g.set_hl(0xD272);
                g.tick(16); g.push16(0x648A); g.pc = 0x6511; return;
            }
            0x648A => {
                g.tick(12); g.set_hl(0xC40D);
                g.tick(16); g.push16(0x6490); g.pc = 0x1723; return;
            }
            0x6490 => {
                g.tick(12); g.set_hl(0xC421);
                g.tick(12); g.set_de(0x6533);
                g.tick(16); g.push16(0x6499); g.pc = 0x1723; return;
            }
            0x6499 => {
                g.tick(12); g.set_hl(0xC425);
                g.tick(12); g.set_de(0xCFA3);
                g.tick(12); g.set_bc(0x8205);
                g.tick(16); g.push16(0x64A5); g.pc = 0x3C5B; return;
            }
            0x64A5 => {
                g.tick(12); g.set_hl(0xC449);
                g.tick(12); g.set_de(0x6537);
                g.tick(8); g.a = g.read8(0xFFFA);
                g.tick(8);
                g.a = g.a | 0x04;
                g.tick(8); g.write8(0xFFFA, g.a);
                g.tick(16); g.push16(0x64B4); g.pc = 0x1723; return;
            }
            0x64B4 => {
                g.tick(8); g.a = g.read8(0xFFFA);
                g.tick(8);
                g.a = g.a & 0xFB;
                g.tick(8); g.write8(0xFFFA, g.a);
                g.tick(12); g.set_hl(0xC450);
                g.tick(12); g.set_de(0xCFBB);
                g.tick(8); g.a = 0x04;
                g.pc = 0x64C2;
                if g.should_yield() { return; }
            }
            0x64C2 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x0203);
                g.tick(16); g.push16(0x64CB); g.pc = 0x3C5B; return;
            }
            0x64CB => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0014);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x64C2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x64D7;
                if g.should_yield() { return; }
                continue;
            }
            0x64D7 => {
                g.tick(12); g.set_hl(0xC4A5);
                g.tick(12); g.a = g.read8(0xCF9F);
                g.tick(16); g.push16(0x64E0); g.pc = 0x651D; return;
            }
            0x64E0 => {
                g.tick(12); g.set_hl(0xC4B9);
                g.tick(12); g.a = g.read8(0xCFA0);
                g.tick(16); g.push16(0x64E9); g.pc = 0x651D; return;
            }
            0x64E9 => {
                g.tick(12); g.set_hl(0xC4CD);
                g.tick(12); g.a = g.read8(0xCFA1);
                g.tick(16); g.push16(0x64F2); g.pc = 0x651D; return;
            }
            0x64F2 => {
                g.tick(12); g.set_hl(0xC4E1);
                g.tick(12); g.a = g.read8(0xCFA2);
                g.tick(16); g.push16(0x64FB); g.pc = 0x651D; return;
            }
            0x64FB => {
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x6500); g.pc = 0x3E05; return;
            }
            0x6500 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x6507); g.pc = 0x3DDB; return;
            }
            0x6507 => {
                g.tick(16); g.push16(0x650A); g.pc = 0x3DE0; return;
            }
            0x650A => {
                g.tick(12); g.set_hl(0xC3B5);
                g.tick(16); g.push16(0x6510); g.pc = 0x1144; return;
            }
            0x6510 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6511 => {
                g.tick(12); g.set_bc(0x000B);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x651A); g.pc = 0x3A74; return;
            }
            0x651A => {
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x651D => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6528;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6520;
                if g.should_yield() { return; }
                continue;
            }
            0x6520 => {
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x6526); g.pc = 0x2F4D; return;
            }
            0x6526 => {
                g.tick(12);
                g.pc = 0x652B;
                if g.should_yield() { return; }
                continue;
            }
            0x6528 => {
                g.tick(12); g.set_de(0x6554);
                g.pc = 0x652B;
                if g.should_yield() { return; }
            }
            0x652B => {
                g.tick(16); g.push16(0x652E); g.pc = 0x1723; return;
            }
            0x652E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6A02 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x94);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6A08;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3a_6a08(g: &mut Gb) {
    loop {
        match g.pc {
            0x6A08 => {
                g.tick(12); g.set_hl(0x6A20);
                g.tick(12); g.a = g.read8(0xCD2D);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x6A0F;
                if g.should_yield() { return; }
            }
            0x6A0F => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6A18;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6A14;
                if g.should_yield() { return; }
                continue;
            }
            0x6A14 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6A16;
                if g.should_yield() { return; }
                continue;
            }
            0x6A16 => {
                g.tick(12);
                g.pc = 0x6A0F;
                if g.should_yield() { return; }
                continue;
            }
            0x6A18 => {
                g.tick(12); g.a = g.read8(0xCF13);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16);
                g.pc = 0x353E;
                return;
            }
            0x7DFF => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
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

