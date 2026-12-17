// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x1C (part 4).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_1c_7997(g: &mut Gb) {
    loop {
        match g.pc {
            0x7997 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0x4000, g.a);
                g.tick(12); g.set_hl(0xA598);
                g.tick(12); g.set_bc(0x0F8B);
                g.tick(16); g.push16(0x79A5); g.pc = 0x7B9F; return;
            }
            0x79A5 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xB523);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x79BE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x79AD;
                if g.should_yield() { return; }
                continue;
            }
            0x79AD => {
                g.tick(12); g.set_hl(0xA598);
                g.tick(12); g.set_bc(0x0F8B);
                g.tick(16); g.push16(0x79B6); g.pc = 0x7B9F; return;
            }
            0x79B6 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xB523);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x7A59;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x79BE;
                if g.should_yield() { return; }
                continue;
            }
            0x79BE => {
                g.tick(12); g.set_hl(0xA598);
                g.tick(12); g.set_de(0xD157);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x79CA); g.pc = 0x00B1; return;
            }
            0x79CA => {
                g.tick(12); g.set_hl(0xA5A3);
                g.tick(12); g.set_de(0xD2F6);
                g.tick(12); g.set_bc(0x0789);
                g.tick(16); g.push16(0x79D6); g.pc = 0x00B1; return;
            }
            0x79D6 => {
                g.tick(12); g.set_hl(0xD366);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xAD2C);
                g.tick(12); g.set_de(0xC100);
                g.tick(12); g.set_bc(0x0200);
                g.tick(16); g.push16(0x79E7); g.pc = 0x00B1; return;
            }
            0x79E7 => {
                g.tick(12); g.a = g.read8(0xB522);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(12); g.set_hl(0xB0C0);
                g.tick(12); g.set_de(0xDA7F);
                g.tick(12); g.set_bc(0x0462);
                g.tick(16); g.push16(0x79F8); g.pc = 0x00B1; return;
            }
            0x79F8 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(16);
                g.pc = 0x7A5A;
                if g.should_yield() { return; }
                continue;
            }
            0x79FC => {
                g.tick(16); g.push16(0x79FF); g.pc = 0x7E9F; return;
            }
            0x79FF => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0x4000, g.a);
                g.tick(12); g.set_hl(0xA598);
                g.tick(12); g.set_bc(0x0F8B);
                g.tick(16); g.push16(0x7A0D); g.pc = 0x7B9F; return;
            }
            0x7A0D => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xB523);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A59;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A14;
                if g.should_yield() { return; }
                continue;
            }
            0x7A14 => {
                g.tick(12); g.set_hl(0xB0C0);
                g.tick(12); g.set_de(0xDA7F);
                g.tick(12); g.set_bc(0x0462);
                g.tick(16); g.push16(0x7A20); g.pc = 0x00B1; return;
            }
            0x7A20 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(16);
                g.pc = 0x7A5A;
                if g.should_yield() { return; }
                continue;
            }
            0x7A24 => {
                g.tick(16); g.push16(0x7A27); g.pc = 0x7E9F; return;
            }
            0x7A27 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0x4000, g.a);
                g.tick(12); g.set_hl(0xA598);
                g.tick(12); g.set_bc(0x0F8B);
                g.tick(16); g.push16(0x7A35); g.pc = 0x7B9F; return;
            }
            0x7A35 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xB523);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x7A59;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x7A3D;
                if g.should_yield() { return; }
                continue;
            }
            0x7A3D => {
                g.tick(12); g.set_hl(0xAF2C);
                g.tick(12); g.set_de(0xD162);
                g.tick(12); g.set_bc(0x0194);
                g.tick(16); g.push16(0x7A49); g.pc = 0x00B1; return;
            }
            0x7A49 => {
                g.tick(12); g.set_hl(0xA5A3);
                g.tick(12); g.set_de(0xD2F6);
                g.tick(12); g.set_bc(0x0026);
                g.tick(16); g.push16(0x7A55); g.pc = 0x00B1; return;
            }
            0x7A55 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(16);
                g.pc = 0x7A5A;
                if g.should_yield() { return; }
                continue;
            }
            0x7A59 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.pc = 0x7A5A;
                if g.should_yield() { return; }
            }
            0x7A5A => {
                g.tick(16); g.push16(0x7A5D); g.pc = 0x7EAA; return;
            }
            0x7A5D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7A67 => {
                g.tick(8); g.b = 0x01;
                g.tick(12); g.set_hl(0x5D58);
                g.tick(16); g.push16(0x7A6F); g.pc = 0x3E84; return;
            }
            0x7A6F => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x7A74); g.pc = 0x372F; return;
            }
            0x7A74 => {
                g.tick(12); g.set_hl(0x7AD1);
                g.tick(16); g.push16(0x7A7A); g.pc = 0x7ABC; return;
            }
            0x7A7A => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7A7C;
                if g.should_yield() { return; }
                continue;
            }
            0x7A7C => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x7A81); g.pc = 0x372F; return;
            }
            0x7A81 => {
                g.tick(12); g.a = g.read8(0xD087);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A95;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A88;
                if g.should_yield() { return; }
                continue;
            }
            0x7A88 => {
                g.tick(16); g.push16(0x7A8B); g.pc = 0x7DF7; return;
            }
            0x7A8B => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A95;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A8D;
                if g.should_yield() { return; }
                continue;
            }
            0x7A8D => {
                g.tick(12); g.set_hl(0x7AE0);
                g.tick(16); g.push16(0x7A93); g.pc = 0x7ABC; return;
            }
            0x7A93 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7A95;
                if g.should_yield() { return; }
                continue;
            }
            0x7A95 => {
                g.tick(16); g.push16(0x7A98); g.pc = 0x7B91; return;
            }
            0x7A98 => {
                g.tick(12); g.set_hl(0x7AD6);
                g.tick(16); g.push16(0x7A9E); g.pc = 0x3C36; return;
            }
            0x7A9E => {
                g.tick(8); g.c = 0x80;
                g.tick(16); g.push16(0x7AA3); g.pc = 0x372F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_7aa3(g: &mut Gb) {
    loop {
        match g.pc {
            0x7AA3 => {
                g.tick(12); g.set_hl(0x7ADB);
                g.tick(16); g.push16(0x7AA9); g.pc = 0x3C36; return;
            }
            0x7AA9 => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x7AAE); g.pc = 0x372F; return;
            }
            0x7AAE => {
                g.tick(8); g.a = 0xB6;
                g.tick(16); g.push16(0x7AB3); g.pc = 0x3736; return;
            }
            0x7AB3 => {
                g.tick(16); g.push16(0x7AB6); g.pc = 0x373E; return;
            }
            0x7AB6 => {
                g.tick(8); g.c = 0x1E;
                g.tick(16); g.push16(0x7ABB); g.pc = 0x372F; return;
            }
            0x7ABB => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7ABC => {
                g.tick(16); g.push16(0x7ABF); g.pc = 0x3C36; return;
            }
            0x7ABF => {
                g.tick(12); g.set_hl(0xC42C);
                g.tick(12); g.set_bc(0x0801);
                g.tick(8); g.a = 0x14;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x7ACD); g.pc = 0x3010; return;
            }
            0x7ACD => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7AE5 => {
                g.tick(16); g.push16(0x7AE8); g.pc = 0x7E9F; return;
            }
            0x7AE8 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0x4000, g.a);
                g.tick(12); g.set_hl(0xD157);
                g.tick(12); g.set_de(0xA598);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x7AF9); g.pc = 0x00B1; return;
            }
            0x7AF9 => {
                g.tick(12); g.set_hl(0xD2F6);
                g.tick(12); g.set_de(0xA5A3);
                g.tick(12); g.set_bc(0x0789);
                g.tick(16); g.push16(0x7B05); g.pc = 0x00B1; return;
            }
            0x7B05 => {
                g.tick(12); g.set_hl(0xC100);
                g.tick(12); g.set_de(0xAD2C);
                g.tick(12); g.set_bc(0x0200);
                g.tick(16); g.push16(0x7B11); g.pc = 0x00B1; return;
            }
            0x7B11 => {
                g.tick(12); g.set_hl(0xDA7F);
                g.tick(12); g.set_de(0xB0C0);
                g.tick(12); g.set_bc(0x0462);
                g.tick(16); g.push16(0x7B1D); g.pc = 0x00B1; return;
            }
            0x7B1D => {
                g.tick(8); g.a = g.read8(0xFFD7);
                g.tick(12); g.write8(0xB522, g.a);
                g.tick(12); g.set_hl(0xA598);
                g.tick(12); g.set_bc(0x0F8B);
                g.tick(16); g.push16(0x7B2B); g.pc = 0x7B9F; return;
            }
            0x7B2B => {
                g.tick(12); g.write8(0xB523, g.a);
                g.tick(16); g.push16(0x7B31); g.pc = 0x7EAA; return;
            }
            0x7B31 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7B32 => {
                g.tick(16); g.push16(0x7B35); g.pc = 0x7E9F; return;
            }
            0x7B35 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0x4000, g.a);
                g.tick(12); g.set_hl(0xDA7F);
                g.tick(12); g.set_de(0xB0C0);
                g.tick(12); g.set_bc(0x0462);
                g.tick(16); g.push16(0x7B46); g.pc = 0x00B1; return;
            }
            0x7B46 => {
                g.tick(12); g.set_hl(0xA598);
                g.tick(12); g.set_bc(0x0F8B);
                g.tick(16); g.push16(0x7B4F); g.pc = 0x7B9F; return;
            }
            0x7B4F => {
                g.tick(12); g.write8(0xB523, g.a);
                g.tick(16); g.push16(0x7B55); g.pc = 0x7EAA; return;
            }
            0x7B55 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7B56 => {
                g.tick(16); g.push16(0x7B59); g.pc = 0x7E9F; return;
            }
            0x7B59 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0x4000, g.a);
                g.tick(12); g.set_hl(0xD162);
                g.tick(12); g.set_de(0xAF2C);
                g.tick(12); g.set_bc(0x0194);
                g.tick(16); g.push16(0x7B6A); g.pc = 0x00B1; return;
            }
            0x7B6A => {
                g.tick(12); g.set_hl(0xD2F6);
                g.tick(12); g.set_de(0xA5A3);
                g.tick(12); g.set_bc(0x0026);
                g.tick(16); g.push16(0x7B76); g.pc = 0x00B1; return;
            }
            0x7B76 => {
                g.tick(12); g.set_hl(0xD46F);
                g.tick(12); g.set_de(0xA71C);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.set_hl(0xA598);
                g.tick(12); g.set_bc(0x0F8B);
                g.tick(16); g.push16(0x7B8A); g.pc = 0x7B9F; return;
            }
            0x7B8A => {
                g.tick(12); g.write8(0xB523, g.a);
                g.tick(16); g.push16(0x7B90); g.pc = 0x7EAA; return;
            }
            0x7B90 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7B91 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD087, g.a);
                g.tick(16); g.push16(0x7B99); g.pc = 0x7AE5; return;
            }
            0x7B99 => {
                g.tick(16); g.push16(0x7B9C); g.pc = 0x7B32; return;
            }
            0x7B9C => {
                g.tick(16);
                g.pc = 0x7B56;
                if g.should_yield() { return; }
                continue;
            }
            0x7B9F => {
                g.tick(8); g.d = 0x00;
                g.pc = 0x7BA1;
                if g.should_yield() { return; }
            }
            0x7BA1 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7BA1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7BA9;
                if g.should_yield() { return; }
                continue;
            }
            0x7BA9 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7DF7 => {
                g.tick(16); g.push16(0x7DFA); g.pc = 0x7E9F; return;
            }
            0x7DFA => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0x4000, g.a);
                g.tick(12); g.a = g.read8(0xA598);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7E25;
                    return;
                }
                g.tick(8);
                g.pc = 0x7E05;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_7e05(g: &mut Gb) {
    loop {
        match g.pc {
            0x7E05 => {
                g.tick(12); g.set_hl(0xA598);
                g.tick(12); g.set_bc(0x0F8B);
                g.tick(16); g.push16(0x7E0E); g.pc = 0x7B9F; return;
            }
            0x7E0E => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xB523);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7E25;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E15;
                if g.should_yield() { return; }
                continue;
            }
            0x7E15 => {
                g.tick(12); g.set_hl(0xA605);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD358);
                g.tick(4); let v_t = g.l; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7E25;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E21;
                if g.should_yield() { return; }
                continue;
            }
            0x7E21 => {
                g.tick(12); g.a = g.read8(0xD359);
                g.tick(4); let v_t = g.h; g.alu_cp(v_t);
                g.pc = 0x7E25;
                if g.should_yield() { return; }
            }
            0x7E25 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0x6000, g.a);
                g.tick(12); g.write8(0x0000, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7E2E => {
                g.tick(12); g.a = g.read8(0xD5A1);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.alu_cp(0x32);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7E49;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E36;
                if g.should_yield() { return; }
                continue;
            }
            0x7E36 => {
                g.tick(12); g.set_hl(0xA598);
                g.tick(12); g.set_bc(0x0060);
                g.tick(16); g.push16(0x7E3F); g.pc = 0x3A74; return;
            }
            0x7E3F => {
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(12); g.set_hl(0xCC5B);
                g.tick(12); g.set_bc(0x0060);
                g.tick(12);
                g.pc = 0x7E72;
                if g.should_yield() { return; }
                continue;
            }
            0x7E49 => {
                g.tick(12); g.set_hl(0xA5F8);
                g.tick(12); g.set_de(0xA598);
                g.tick(12); g.set_bc(0x1260);
                g.tick(16); g.push16(0x7E55); g.pc = 0x7E72; return;
            }
            0x7E55 => {
                g.tick(12); g.set_hl(0xCC5B);
                g.tick(12); g.set_de(0xB7F8);
                g.tick(12); g.set_bc(0x0060);
                g.tick(12);
                g.pc = 0x7E72;
                if g.should_yield() { return; }
                continue;
            }
            0x7E72 => {
                g.tick(16); g.push16(0x7E75); g.pc = 0x7E9F; return;
            }
            0x7E75 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0x4000, g.a);
                g.tick(16); g.push16(0x7E7C); g.pc = 0x00B1; return;
            }
            0x7E7C => {
                g.tick(16); g.push16(0x7E7F); g.pc = 0x7EAA; return;
            }
            0x7E7F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7E80 => {
                g.tick(16); g.push16(0x7E83); g.pc = 0x7E9F; return;
            }
            0x7E83 => {
                g.tick(8); g.a = 0x04;
                g.pc = 0x7E85;
                if g.should_yield() { return; }
            }
            0x7E85 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x7E8A); g.pc = 0x7E91; return;
            }
            0x7E8A => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7E85;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E8D;
                if g.should_yield() { return; }
                continue;
            }
            0x7E8D => {
                g.tick(16); g.push16(0x7E90); g.pc = 0x7EAA; return;
            }
            0x7E90 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7E91 => {
                g.tick(12); g.write8(0x4000, g.a);
                g.tick(12); g.set_hl(0xA000);
                g.tick(12); g.set_bc(0x2000);
                g.tick(8); g.a = 0xFF;
                g.tick(16);
                g.pc = 0x166E;
                return;
            }
            0x7E9F => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0x6000, g.a);
                g.tick(8); g.a = 0x0A;
                g.tick(12); g.write8(0x0000, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7EAA => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0x6000, g.a);
                g.tick(12); g.write8(0x0000, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

