// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x01 (part 4).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_01_67ad(g: &mut Gb) {
    loop {
        match g.pc {
            0x67AD => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.write8(0xFFBB, g.a);
                g.tick(8); g.a = g.read8(0xFF8D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x67BC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x67B7;
                if g.should_yield() { return; }
                continue;
            }
            0x67B7 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(12);
                g.pc = 0x67BF;
                if g.should_yield() { return; }
                continue;
            }
            0x67BC => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x67BF;
                if g.should_yield() { return; }
            }
            0x67BF => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x67AD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x67C2;
                if g.should_yield() { return; }
                continue;
            }
            0x67C2 => {
                g.tick(8); g.a = g.read8(0xFF8D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x67CA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x67C7;
                if g.should_yield() { return; }
                continue;
            }
            0x67C7 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x67CA;
                if g.should_yield() { return; }
            }
            0x67CA => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x67D1); g.pc = 0x3DDB; return;
            }
            0x67D1 => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(8); g.a = g.read8(0xFF8D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x67DE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x67DB;
                if g.should_yield() { return; }
                continue;
            }
            0x67DB => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x67DF;
                if g.should_yield() { return; }
                continue;
            }
            0x67DE => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.pc = 0x67DF;
                if g.should_yield() { return; }
            }
            0x67DF => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF8B, g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x67AD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x67E8;
                if g.should_yield() { return; }
                continue;
            }
            0x67E8 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x67EC => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x0A09);
                g.tick(16); g.push16(0x67F6); g.pc = 0x16F0; return;
            }
            0x67F6 => {
                g.tick(12); g.set_hl(0xC3A3);
                g.tick(12); g.set_de(0x6822);
                g.tick(16); g.push16(0x67FF); g.pc = 0x1723; return;
            }
            0x67FF => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.set_hl(0xC3CA);
                g.tick(16); g.push16(0x6806); g.pc = 0x1723; return;
            }
            0x6806 => {
                g.tick(16); g.push16(0x6809); g.pc = 0x231C; return;
            }
            0x6809 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.write8(0xCC2A, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC25, g.a);
                g.tick(12); g.write8(0xCC29, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC24, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC28, g.a);
                g.tick(16);
                g.pc = 0x3AAB;
                return;
            }
            0x6858 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.c = 0x00;
                g.pc = 0x685B;
                if g.should_yield() { return; }
            }
            0x685B => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.pc = 0x685D;
                if g.should_yield() { return; }
            }
            0x685D => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x50);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x685D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6862;
                if g.should_yield() { return; }
                continue;
            }
            0x6862 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6869;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6866;
                if g.should_yield() { return; }
                continue;
            }
            0x6866 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(12);
                g.pc = 0x685B;
                if g.should_yield() { return; }
                continue;
            }
            0x6869 => {
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(12); g.set_de(0xCD6D);
                g.tick(12); g.set_bc(0x0014);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x68A6 => {
                g.tick(12); g.set_de(0xD346);
                g.tick(12); g.set_hl(0xFF9F);
                g.tick(8); g.c = 0x03;
                g.tick(16); g.push16(0x68B1); g.pc = 0x3A7B; return;
            }
            0x68B1 => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x68B2;
                if g.should_yield() { return; }
                continue;
            }
            0x68B2 => {
                g.tick(12); g.set_de(0xD348);
                g.tick(12); g.set_hl(0xFFA1);
                g.tick(8); g.c = 0x03;
                g.tick(8); g.a = 0x0C;
                g.tick(16); g.push16(0x68BF); g.pc = 0x3EB4; return;
            }
            0x68BF => {
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x68C7); g.pc = 0x3010; return;
            }
            0x68C7 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x68C9 => {
                g.tick(12); g.a = g.read8(0xCF93);
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x2B4D;
                    return;
                }
                g.tick(12);
                g.pc = 0x68D1;
                if g.should_yield() { return; }
                continue;
            }
            0x68D1 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCF8A);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC36);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x2B4D;
                    return;
                }
                g.tick(12);
                g.pc = 0x68EC;
                if g.should_yield() { return; }
                continue;
            }
            0x68EC => {
                g.tick(12); g.a = g.read8(0xCC35);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6906;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x68F2;
                if g.should_yield() { return; }
                continue;
            }
            0x68F2 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC36);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x6903); g.pc = 0x372F; return;
            }
            0x6903 => {
                g.tick(16);
                g.pc = 0x2B4D;
                return;
            }
            0x6906 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC36);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC35);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x2B4D;
                    return;
                }
                g.tick(12);
                g.pc = 0x6917;
                if g.should_yield() { return; }
                continue;
            }
            0x6917 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x6920); g.pc = 0x372F; return;
            }
            0x6920 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0xCF8A);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC36);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xCC35);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6941;
                    return;
                }
                g.tick(8);
                g.pc = 0x6940;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_6940(g: &mut Gb) {
    loop {
        match g.pc {
            0x6940 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x6941;
                if g.should_yield() { return; }
            }
            0x6941 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6961;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6947;
                if g.should_yield() { return; }
                continue;
            }
            0x6947 => {
                g.tick(8); g.write8(0xFF95, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.a = g.read8(0xFF95);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16);
                g.pc = 0x2B4D;
                return;
            }
            0x6961 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.alu_cp(0x64);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6972;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x696A;
                if g.should_yield() { return; }
                continue;
            }
            0x696A => {
                g.tick(8); g.alu_sub(0x63);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.a = 0x63;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x699C;
                if g.should_yield() { return; }
                continue;
            }
            0x6972 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCF8A);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD129, g.a);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6985;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6982;
                if g.should_yield() { return; }
                continue;
            }
            0x6982 => {
                g.tick(12); g.write8(0xCC28, g.a);
                g.pc = 0x6985;
                if g.should_yield() { return; }
            }
            0x6985 => {
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x698A;
                if g.should_yield() { return; }
            }
            0x698A => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6995;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6990;
                if g.should_yield() { return; }
                continue;
            }
            0x6990 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12);
                g.pc = 0x698A;
                if g.should_yield() { return; }
                continue;
            }
            0x6995 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC36, g.a);
                g.tick(12); g.write8(0xCC26, g.a);
                g.pc = 0x699C;
                if g.should_yield() { return; }
            }
            0x699C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16);
                g.pc = 0x2B4D;
                return;
            }
            0x69A5 => {
                g.tick(12); g.a = g.read8(0xCC36);
                g.tick(12); g.write8(0xD07D, g.a);
                g.tick(16); g.push16(0x69AE); g.pc = 0x231C; return;
            }
            0x69AE => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF0A, g.a);
                g.pc = 0x69B2;
                if g.should_yield() { return; }
            }
            0x69B2 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC36, g.a);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.write8(0xCC2F, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCF92, g.a);
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x69C8); g.pc = 0x3010; return;
            }
            0x69C8 => {
                g.tick(8); g.a = 0x15;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x69D0); g.pc = 0x3010; return;
            }
            0x69D0 => {
                g.tick(12); g.set_hl(0xD127);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.a = g.read8(0xD12D);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6B7C;
                    return;
                }
                g.tick(12);
                g.pc = 0x69DE;
                if g.should_yield() { return; }
                continue;
            }
            0x69DE => {
                g.tick(12); g.a = g.read8(0xD12C);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6AA3;
                    return;
                }
                g.tick(12);
                g.pc = 0x69E5;
                if g.should_yield() { return; }
                continue;
            }
            0x69E5 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x69ED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x69E9;
                if g.should_yield() { return; }
                continue;
            }
            0x69E9 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6B7C;
                    return;
                }
                g.tick(12);
                g.pc = 0x69ED;
                if g.should_yield() { return; }
                continue;
            }
            0x69ED => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF92, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD11A, g.a);
                g.tick(12); g.set_hl(0x5B54);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x69FE); g.pc = 0x3E84; return;
            }
            0x69FE => {
                g.tick(12); g.a = g.read8(0xD31C);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6A97;
                    return;
                }
                g.tick(12);
                g.pc = 0x6A05;
                if g.should_yield() { return; }
                continue;
            }
            0x6A05 => {
                g.tick(12); g.set_hl(0x6BAA);
                g.tick(16); g.push16(0x6A0B); g.pc = 0x3C36; return;
            }
            0x6A0B => {
                g.tick(16); g.push16(0x6A0E); g.pc = 0x370F; return;
            }
            0x6A0E => {
                g.tick(16); g.push16(0x6A11); g.pc = 0x371B; return;
            }
            0x6A11 => {
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x6A19); g.pc = 0x3010; return;
            }
            0x6A19 => {
                g.tick(12); g.set_hl(0xD31C);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xCF8A, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xCF8B, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF92, g.a);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCF93, g.a);
                g.tick(16); g.push16(0x6A33); g.pc = 0x2AE0; return;
            }
            0x6A33 => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x6B4D;
                    return;
                }
                g.tick(12);
                g.pc = 0x6A36;
                if g.should_yield() { return; }
                continue;
            }
            0x6A36 => {
                g.tick(16); g.push16(0x6A39); g.pc = 0x3001; return;
            }
            0x6A39 => {
                g.tick(12); g.a = g.read8(0xD123);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6A8E;
                    return;
                }
                g.tick(8);
                g.pc = 0x6A3F;
                if g.should_yield() { return; }
                continue;
            }
            0x6A3F => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(16); g.push16(0x6A45); g.pc = 0x2F35; return;
            }
            0x6A45 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6A8E;
                    return;
                }
                g.tick(8);
                g.pc = 0x6A47;
                if g.should_yield() { return; }
                continue;
            }
            0x6A47 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCF93, g.a);
                g.tick(8); g.write8(0xFF8E, g.a);
                g.tick(16); g.push16(0x6A51); g.pc = 0x2C51; return;
            }
            0x6A51 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6A0E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6A54;
                if g.should_yield() { return; }
                continue;
            }
            0x6A54 => {
                g.tick(12); g.set_hl(0x6BAF);
                g.tick(12); g.set_bc(0x0E01);
                g.tick(16); g.push16(0x6A5D); g.pc = 0x3C36; return;
            }
            0x6A5D => {
                g.tick(12); g.set_hl(0xC43A);
                g.tick(12); g.set_bc(0x080F);
                g.tick(8); g.a = 0x14;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x6A6B); g.pc = 0x3010; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_6a6b(g: &mut Gb) {
    loop {
        match g.pc {
            0x6A6B => {
                g.tick(12); g.a = g.read8(0xD12D);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6A0E;
                    return;
                }
                g.tick(8);
                g.pc = 0x6A72;
                if g.should_yield() { return; }
                continue;
            }
            0x6A72 => {
                g.tick(12); g.a = g.read8(0xD12C);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6A0E;
                    return;
                }
                g.tick(8);
                g.pc = 0x6A78;
                if g.should_yield() { return; }
                continue;
            }
            0x6A78 => {
                g.tick(12); g.a = g.read8(0xCF0A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6A82;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6A7E;
                if g.should_yield() { return; }
                continue;
            }
            0x6A7E => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCF0A, g.a);
                g.pc = 0x6A82;
                if g.should_yield() { return; }
            }
            0x6A82 => {
                g.tick(16); g.push16(0x6A85); g.pc = 0x2AA0; return;
            }
            0x6A85 => {
                g.tick(12); g.set_hl(0xD31C);
                g.tick(16); g.push16(0x6A8B); g.pc = 0x2ABD; return;
            }
            0x6A8B => {
                g.tick(16);
                g.pc = 0x6A0E;
                return;
            }
            0x6A8E => {
                g.tick(12); g.set_hl(0x6BB9);
                g.tick(16); g.push16(0x6A94); g.pc = 0x3C36; return;
            }
            0x6A94 => {
                g.tick(16);
                g.pc = 0x6B4D;
                return;
            }
            0x6A97 => {
                g.tick(12); g.set_hl(0x6BB4);
                g.tick(16); g.push16(0x6A9D); g.pc = 0x3C36; return;
            }
            0x6A9D => {
                g.tick(16); g.push16(0x6AA0); g.pc = 0x370F; return;
            }
            0x6AA0 => {
                g.tick(16);
                g.pc = 0x6B4D;
                return;
            }
            0x6AA3 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF92, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD11A, g.a);
                g.tick(12); g.set_hl(0x5B54);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x6AB5); g.pc = 0x3E84; return;
            }
            0x6AB5 => {
                g.tick(12); g.set_hl(0x6B91);
                g.tick(16); g.push16(0x6ABB); g.pc = 0x3C36; return;
            }
            0x6ABB => {
                g.tick(16); g.push16(0x6ABE); g.pc = 0x370F; return;
            }
            0x6ABE => {
                g.tick(16); g.push16(0x6AC1); g.pc = 0x371B; return;
            }
            0x6AC1 => {
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x6AC9); g.pc = 0x3010; return;
            }
            0x6AC9 => {
                g.tick(12); g.set_hl(0xCF7A);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xCF8A, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xCF8B, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCF92, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCF93, g.a);
                g.tick(16); g.push16(0x6AE3); g.pc = 0x2AE0; return;
            }
            0x6AE3 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6B4D;
                    return;
                }
                g.tick(8);
                g.pc = 0x6AE5;
                if g.should_yield() { return; }
                continue;
            }
            0x6AE5 => {
                g.tick(8); g.a = 0x63;
                g.tick(12); g.write8(0xCF96, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8E, g.a);
                g.tick(16); g.push16(0x6AF0); g.pc = 0x2C51; return;
            }
            0x6AF0 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6ABE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6AF3;
                if g.should_yield() { return; }
                continue;
            }
            0x6AF3 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x6AFC); g.pc = 0x2EC4; return;
            }
            0x6AFC => {
                g.tick(16); g.push16(0x6AFF); g.pc = 0x3813; return;
            }
            0x6AFF => {
                g.tick(12); g.set_hl(0x6B96);
                g.tick(16); g.push16(0x6B05); g.pc = 0x3C36; return;
            }
            0x6B05 => {
                g.tick(12); g.set_hl(0xC43A);
                g.tick(12); g.set_bc(0x080F);
                g.tick(8); g.a = 0x14;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x6B13); g.pc = 0x3010; return;
            }
            0x6B13 => {
                g.tick(12); g.a = g.read8(0xD12D);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6ABE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6B1B;
                if g.should_yield() { return; }
                continue;
            }
            0x6B1B => {
                g.tick(12); g.a = g.read8(0xD12C);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6ABE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6B21;
                if g.should_yield() { return; }
                continue;
            }
            0x6B21 => {
                g.tick(16); g.push16(0x6B24); g.pc = 0x6B61; return;
            }
            0x6B24 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6B6C;
                    return;
                }
                g.tick(8);
                g.pc = 0x6B26;
                if g.should_yield() { return; }
                continue;
            }
            0x6B26 => {
                g.tick(12); g.set_hl(0xD31C);
                g.tick(16); g.push16(0x6B2C); g.pc = 0x2ACD; return;
            }
            0x6B2C => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6B74;
                    return;
                }
                g.tick(8);
                g.pc = 0x6B2E;
                if g.should_yield() { return; }
                continue;
            }
            0x6B2E => {
                g.tick(16); g.push16(0x6B31); g.pc = 0x2A98; return;
            }
            0x6B31 => {
                g.tick(12); g.a = g.read8(0xCF0A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6B3C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6B37;
                if g.should_yield() { return; }
                continue;
            }
            0x6B37 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF0A, g.a);
                g.pc = 0x6B3C;
                if g.should_yield() { return; }
            }
            0x6B3C => {
                g.tick(8); g.a = 0xB2;
                g.tick(16); g.push16(0x6B41); g.pc = 0x3736; return;
            }
            0x6B41 => {
                g.tick(16); g.push16(0x6B44); g.pc = 0x373E; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_6b44(g: &mut Gb) {
    loop {
        match g.pc {
            0x6B44 => {
                g.tick(12); g.set_hl(0x6B9B);
                g.tick(16); g.push16(0x6B4A); g.pc = 0x3C36; return;
            }
            0x6B4A => {
                g.tick(16);
                g.pc = 0x6ABE;
                return;
            }
            0x6B4D => {
                g.tick(16); g.push16(0x6B50); g.pc = 0x371B; return;
            }
            0x6B50 => {
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x6B58); g.pc = 0x3010; return;
            }
            0x6B58 => {
                g.tick(12); g.set_hl(0x6BC3);
                g.tick(16); g.push16(0x6B5E); g.pc = 0x3C36; return;
            }
            0x6B5E => {
                g.tick(16);
                g.pc = 0x69B2;
                return;
            }
            0x6B61 => {
                g.tick(12); g.set_de(0xD346);
                g.tick(12); g.set_hl(0xFF9F);
                g.tick(8); g.c = 0x03;
                g.tick(16);
                g.pc = 0x3A7B;
                return;
            }
            0x6B6C => {
                g.tick(12); g.set_hl(0x6BA0);
                g.tick(16); g.push16(0x6B72); g.pc = 0x3C36; return;
            }
            0x6B72 => {
                g.tick(12);
                g.pc = 0x6B4D;
                if g.should_yield() { return; }
                continue;
            }
            0x6B74 => {
                g.tick(12); g.set_hl(0x6BA5);
                g.tick(16); g.push16(0x6B7A); g.pc = 0x3C36; return;
            }
            0x6B7A => {
                g.tick(12);
                g.pc = 0x6B4D;
                if g.should_yield() { return; }
                continue;
            }
            0x6B7C => {
                g.tick(12); g.set_hl(0x6BBE);
                g.tick(16); g.push16(0x6B82); g.pc = 0x3C36; return;
            }
            0x6B82 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16); g.push16(0x6B8A); g.pc = 0x231C; return;
            }
            0x6B8A => {
                g.tick(12); g.a = g.read8(0xD07D);
                g.tick(12); g.write8(0xCC36, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6BC8 => {
                g.tick(16); g.push16(0x6BCB); g.pc = 0x370F; return;
            }
            0x6BCB => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(16); g.push16(0x6BD4); g.pc = 0x139A; return;
            }
            0x6BD4 => {
                g.tick(12); g.set_hl(0xCD6D);
                g.tick(12); g.set_de(0xD035);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x6BE0); g.pc = 0x00B1; return;
            }
            0x6BE0 => {
                g.tick(12); g.set_hl(0xD172);
                g.tick(12); g.set_bc(0x002C);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x6BEC); g.pc = 0x3A74; return;
            }
            0x6BEC => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(8); g.b = 0x04;
                g.pc = 0x6BF0;
                if g.should_yield() { return; }
            }
            0x6BF0 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6C10;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6BF4;
                if g.should_yield() { return; }
                continue;
            }
            0x6BF4 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6BF0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6BF8;
                if g.should_yield() { return; }
                continue;
            }
            0x6BF8 => {
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x6BFC); g.pc = 0x6C8C; return;
            }
            0x6BFC => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x6C5F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6C00;
                if g.should_yield() { return; }
                continue;
            }
            0x6C00 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x6C08); g.pc = 0x2F4D; return;
            }
            0x6C08 => {
                g.tick(12); g.set_hl(0x6D4C);
                g.tick(16); g.push16(0x6C0E); g.pc = 0x3C36; return;
            }
            0x6C0E => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x6C10;
                if g.should_yield() { return; }
            }
            0x6C10 => {
                g.tick(12); g.a = g.read8(0xD0DF);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_bc(0x0015);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0x4000);
                g.tick(12); g.set_bc(0x0006);
                g.tick(16); g.push16(0x6C24); g.pc = 0x3A74; return;
            }
            0x6C24 => {
                g.tick(12); g.set_de(0xCEE9);
                g.tick(8); g.a = 0x0E;
                g.tick(16); g.push16(0x6C2C); g.pc = 0x009D; return;
            }
            0x6C2C => {
                g.tick(12); g.a = g.read8(0xCEEE);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6C83;
                    return;
                }
                g.tick(12);
                g.pc = 0x6C39;
                if g.should_yield() { return; }
                continue;
            }
            0x6C39 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6C83;
                    return;
                }
                g.tick(12);
                g.pc = 0x6C44;
                if g.should_yield() { return; }
                continue;
            }
            0x6C44 => {
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(12); g.set_de(0xD01B);
                g.tick(12); g.set_bc(0x0004);
                g.tick(16); g.push16(0x6C4F); g.pc = 0x00B1; return;
            }
            0x6C4F => {
                g.tick(12); g.set_bc(0x0011);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_de(0xD02C);
                g.tick(12); g.set_bc(0x0004);
                g.tick(16); g.push16(0x6C5C); g.pc = 0x00B1; return;
            }
            0x6C5C => {
                g.tick(16);
                g.pc = 0x6C83;
                return;
            }
            0x6C5F => {
                g.tick(12); g.set_hl(0x6D3D);
                g.tick(16); g.push16(0x6C65); g.pc = 0x3C36; return;
            }
            0x6C64 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x6C65;
                if g.should_yield() { return; }
            }
            0x6C65 => {
                g.tick(12); g.set_hl(0xC43A);
                g.tick(12); g.set_bc(0x080F);
                g.tick(8); g.a = 0x14;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x6C73); g.pc = 0x3010; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_6c73(g: &mut Gb) {
    loop {
        match g.pc {
            0x6C73 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6BE0;
                    return;
                }
                g.tick(12);
                g.pc = 0x6C7A;
                if g.should_yield() { return; }
                continue;
            }
            0x6C7A => {
                g.tick(12); g.set_hl(0x6D42);
                g.tick(16); g.push16(0x6C80); g.pc = 0x3C36; return;
            }
            0x6C80 => {
                g.tick(8); g.b = 0x00;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6C83 => {
                g.tick(12); g.set_hl(0x6D31);
                g.tick(16); g.push16(0x6C89); g.pc = 0x3C36; return;
            }
            0x6C89 => {
                g.tick(8); g.b = 0x01;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6C8C => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x6D47);
                g.tick(16); g.push16(0x6C93); g.pc = 0x3C36; return;
            }
            0x6C93 => {
                g.tick(12); g.set_hl(0xC43A);
                g.tick(12); g.set_bc(0x080F);
                g.tick(8); g.a = 0x14;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x6CA1); g.pc = 0x3010; return;
            }
            0x6CA1 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); g.op_rra();
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6CA7;
                if g.should_yield() { return; }
                continue;
            }
            0x6CA7 => {
                g.tick(12); g.set_bc(0xFFFC);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_de(0xD0DB);
                g.tick(12); g.set_bc(0x0004);
                g.tick(16); g.push16(0x6CB5); g.pc = 0x00B1; return;
            }
            0x6CB5 => {
                g.tick(12); g.set_hl(0x5B06);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x6CBD); g.pc = 0x3E84; return;
            }
            0x6CBD => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x6CBE;
                if g.should_yield() { return; }
            }
            0x6CBE => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x6D38);
                g.tick(16); g.push16(0x6CC5); g.pc = 0x3C36; return;
            }
            0x6CC5 => {
                g.tick(12); g.set_hl(0xC430);
                g.tick(12); g.set_bc(0x040E);
                g.tick(16); g.push16(0x6CCE); g.pc = 0x16F0; return;
            }
            0x6CCE => {
                g.tick(12); g.set_hl(0xC446);
                g.tick(12); g.set_de(0xD0E0);
                g.tick(8); g.a = g.read8(0xFFFA);
                g.tick(8);
                g.a = g.a | 0x04;
                g.tick(8); g.write8(0xFFFA, g.a);
                g.tick(16); g.push16(0x6CDD); g.pc = 0x1723; return;
            }
            0x6CDD => {
                g.tick(8); g.a = g.read8(0xFFFA);
                g.tick(8);
                g.a = g.a & 0xFB;
                g.tick(8); g.write8(0xFFFA, g.a);
                g.tick(12); g.set_hl(0xCC24);
                g.tick(8); g.a = 0x08;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x05;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCD6C);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x03;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(12); g.set_hl(0xFFFA);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x6D00); g.pc = 0x3AAB; return;
            }
            0x6D00 => {
                g.tick(12); g.set_hl(0xFFFA);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x6D09); g.pc = 0x371B; return;
            }
            0x6D09 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6D2F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6D0F;
                if g.should_yield() { return; }
                continue;
            }
            0x6D0F => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x6D1D); g.pc = 0x2F3E; return;
            }
            0x6D1D => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.d; g.a = v_t;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6D26;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6D22;
                if g.should_yield() { return; }
                continue;
            }
            0x6D22 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6D26 => {
                g.tick(12); g.set_hl(0x6D92);
                g.tick(16); g.push16(0x6D2C); g.pc = 0x3C36; return;
            }
            0x6D2C => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x6CBE;
                if g.should_yield() { return; }
                continue;
            }
            0x6D2F => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6D52 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xC002, g.a);
                g.tick(16); g.push16(0x6D5E); g.pc = 0x1E64; return;
            }
            0x6D5E => {
                g.tick(12); g.a = g.read8(0xC0EF);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xC0EF, g.a);
                g.tick(12); g.write8(0xC0F0, g.a);
                g.tick(16); g.push16(0x6D6D); g.pc = 0x373E; return;
            }
            0x6D6D => {
                g.tick(8); g.a = 0xAE;
                g.tick(16); g.push16(0x6D72); g.pc = 0x2238; return;
            }
            0x6D72 => {
                g.tick(16); g.push16(0x6D75); g.pc = 0x373E; return;
            }
            0x6D75 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xC0EF, g.a);
                g.tick(12); g.write8(0xC0F0, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC002, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.set_hl(0x6D88);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6D97 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x3A);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6DAA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6D9E;
                if g.should_yield() { return; }
                continue;
            }
            0x6D9E => {
                g.tick(16); g.push16(0x6DA1); g.pc = 0x154A; return;
            }
            0x6DA1 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6DAA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6DA3;
                if g.should_yield() { return; }
                continue;
            }
            0x6DA3 => {
                g.tick(12); g.set_hl(0x6EEB);
                g.tick(16); g.push16(0x6DA9); g.pc = 0x3C36; return;
            }
            0x6DA9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6DAA => {
                g.tick(16); g.push16(0x6DAD); g.pc = 0x370F; return;
            }
            0x6DAD => {
                g.tick(12); g.set_hl(0x6ED0);
                g.tick(16); g.push16(0x6DB3); g.pc = 0x3C36; return;
            }
            0x6DB3 => {
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(2, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6DC4;
                    return;
                }
                g.tick(8);
                g.pc = 0x6DBE;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_6dbe(g: &mut Gb) {
    loop {
        match g.pc {
            0x6DBE => {
                g.tick(12); g.set_hl(0x6ED5);
                g.tick(16); g.push16(0x6DC4); g.pc = 0x3C36; return;
            }
            0x6DC4 => {
                g.tick(16); g.push16(0x6DC7); g.pc = 0x360D; return;
            }
            0x6DC7 => {
                g.tick(16); g.push16(0x6DCA); g.pc = 0x231C; return;
            }
            0x6DCA => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6E9D;
                    return;
                }
                g.tick(12);
                g.pc = 0x6DD1;
                if g.should_yield() { return; }
                continue;
            }
            0x6DD1 => {
                g.tick(16); g.push16(0x6DD4); g.pc = 0x6EF0; return;
            }
            0x6DD4 => {
                g.tick(12); g.set_hl(0x4DB8);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x6DDC); g.pc = 0x3E84; return;
            }
            0x6DDC => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6DF4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6DDE;
                if g.should_yield() { return; }
                continue;
            }
            0x6DDE => {
                g.tick(16); g.push16(0x6DE1); g.pc = 0x154A; return;
            }
            0x6DE1 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6DF4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6DE3;
                if g.should_yield() { return; }
                continue;
            }
            0x6DE3 => {
                g.tick(16); g.push16(0x6DE6); g.pc = 0x0B06; return;
            }
            0x6DE6 => {
                g.tick(16); g.push16(0x6DE9); g.pc = 0x3DDB; return;
            }
            0x6DE9 => {
                g.tick(16); g.push16(0x6DEC); g.pc = 0x231C; return;
            }
            0x6DEC => {
                g.tick(12); g.set_hl(0x5252);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x6DF4); g.pc = 0x3E84; return;
            }
            0x6DF4 => {
                g.tick(12); g.set_hl(0x6EDB);
                g.tick(16); g.push16(0x6DFA); g.pc = 0x3C36; return;
            }
            0x6DFA => {
                g.tick(8); g.c = 0x40;
                g.tick(16); g.push16(0x6DFF); g.pc = 0x372F; return;
            }
            0x6DFF => {
                g.tick(16); g.push16(0x6E02); g.pc = 0x154A; return;
            }
            0x6E02 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6E12;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6E04;
                if g.should_yield() { return; }
                continue;
            }
            0x6E04 => {
                g.tick(16); g.push16(0x6E07); g.pc = 0x152D; return;
            }
            0x6E07 => {
                g.tick(12); g.set_hl(0x4DB8);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x6E0F); g.pc = 0x3E84; return;
            }
            0x6E0F => {
                if g.flag_c() {
                    g.tick(16); g.push16(0x6E12); g.pc = 0x6EAA; return;
                }
                g.tick(12);
                g.pc = 0x6E12;
                if g.should_yield() { return; }
                continue;
            }
            0x6E12 => {
                g.tick(12); g.set_bc(0x0108);
                g.tick(16); g.push16(0x6E18); g.pc = 0x6EBB; return;
            }
            0x6E18 => {
                g.tick(8); g.c = 0x1E;
                g.tick(16); g.push16(0x6E1D); g.pc = 0x372F; return;
            }
            0x6E1D => {
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x448B);
                g.tick(16); g.push16(0x6E25); g.pc = 0x3E84; return;
            }
            0x6E25 => {
                g.tick(8); g.a = 0x07;
                g.tick(16); g.push16(0x6E2A); g.pc = 0x3EB4; return;
            }
            0x6E2A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFC6, g.a);
                g.tick(12); g.a = g.read8(0xC0F0);
                g.tick(12); g.write8(0xC0EF, g.a);
                g.tick(12); g.a = g.read8(0xD35A);
                g.tick(12); g.write8(0xCFC9, g.a);
                g.tick(12); g.write8(0xC0EE, g.a);
                g.tick(16); g.push16(0x6E40); g.pc = 0x2238; return;
            }
            0x6E40 => {
                g.tick(16); g.push16(0x6E43); g.pc = 0x154A; return;
            }
            0x6E43 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6E58;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6E45;
                if g.should_yield() { return; }
                continue;
            }
            0x6E45 => {
                g.tick(12); g.set_hl(0x4DB8);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x6E4D); g.pc = 0x3E84; return;
            }
            0x6E4D => {
                if g.flag_c() {
                    g.tick(16); g.push16(0x6E50); g.pc = 0x6EAA; return;
                }
                g.tick(12);
                g.pc = 0x6E50;
                if g.should_yield() { return; }
                continue;
            }
            0x6E50 => {
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD430, g.a);
                g.tick(16); g.push16(0x6E58); g.pc = 0x1525; return;
            }
            0x6E58 => {
                g.tick(12); g.set_bc(0x0100);
                g.tick(16); g.push16(0x6E5E); g.pc = 0x6EBB; return;
            }
            0x6E5E => {
                g.tick(12); g.set_hl(0x6EE0);
                g.tick(16); g.push16(0x6E64); g.pc = 0x3C36; return;
            }
            0x6E64 => {
                g.tick(12); g.set_hl(0x4DB8);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x6E6C); g.pc = 0x3E84; return;
            }
            0x6E6C => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6E74;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6E6E;
                if g.should_yield() { return; }
                continue;
            }
            0x6E6E => {
                g.tick(12); g.set_bc(0x0F00);
                g.tick(16); g.push16(0x6E74); g.pc = 0x6EBB; return;
            }
            0x6E74 => {
                g.tick(16); g.push16(0x6E77); g.pc = 0x0B06; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_6e77(g: &mut Gb) {
    loop {
        match g.pc {
            0x6E77 => {
                g.tick(16); g.push16(0x6E7A); g.pc = 0x3DDB; return;
            }
            0x6E7A => {
                g.tick(16); g.push16(0x6E7D); g.pc = 0x231C; return;
            }
            0x6E7D => {
                g.tick(12); g.set_hl(0x40D2);
                g.tick(8); g.b = 0x05;
                g.tick(16); g.push16(0x6E85); g.pc = 0x3E84; return;
            }
            0x6E85 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x6E90); g.pc = 0x34A1; return;
            }
            0x6E90 => {
                g.tick(8); g.c = 0x28;
                g.tick(16); g.push16(0x6E95); g.pc = 0x372F; return;
            }
            0x6E95 => {
                g.tick(16); g.push16(0x6E98); g.pc = 0x231C; return;
            }
            0x6E98 => {
                g.tick(16); g.push16(0x6E9B); g.pc = 0x3683; return;
            }
            0x6E9B => {
                g.tick(12);
                g.pc = 0x6EA0;
                if g.should_yield() { return; }
                continue;
            }
            0x6E9D => {
                g.tick(16); g.push16(0x6EA0); g.pc = 0x371B; return;
            }
            0x6EA0 => {
                g.tick(12); g.set_hl(0x6EE5);
                g.tick(16); g.push16(0x6EA6); g.pc = 0x3C36; return;
            }
            0x6EA6 => {
                g.tick(16); g.push16(0x6EA9); g.pc = 0x231C; return;
            }
            0x6EA9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6EAA => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x6EB5); g.pc = 0x34A1; return;
            }
            0x6EB5 => {
                g.tick(8); g.c = 0x40;
                g.tick(16); g.push16(0x6EBA); g.pc = 0x372F; return;
            }
            0x6EBA => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6EBB => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x6EC5); g.pc = 0x3488; return;
            }
            0x6EC5 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x6ECF); g.pc = 0x34A1; return;
            }
            0x6ECF => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6EF0 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x6F0A);
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x6EF8;
                if g.should_yield() { return; }
            }
            0x6EF8 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F02;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6EFD;
                if g.should_yield() { return; }
                continue;
            }
            0x6EFD => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6EF8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F00;
                if g.should_yield() { return; }
                continue;
            }
            0x6F00 => {
                g.tick(12);
                g.pc = 0x6F08;
                if g.should_yield() { return; }
                continue;
            }
            0x6F02 => {
                g.tick(12); g.a = g.read8(0xD364);
                g.tick(12); g.write8(0xD718, g.a);
                g.pc = 0x6F08;
                if g.should_yield() { return; }
            }
            0x6F08 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6F0E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF93, g.a);
                g.tick(12); g.a = g.read8(0xCF0C);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F3C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F19;
                if g.should_yield() { return; }
                continue;
            }
            0x6F19 => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F33;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F1E;
                if g.should_yield() { return; }
                continue;
            }
            0x6F1E => {
                g.tick(12); g.a = g.read8(0xD74A);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                g.tick(12); g.set_hl(0xC3AA);
                g.tick(12); g.set_bc(0x0E08);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F39;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F2B;
                if g.should_yield() { return; }
                continue;
            }
            0x6F2B => {
                g.tick(12); g.set_hl(0xC3AA);
                g.tick(12); g.set_bc(0x0C08);
                g.tick(12);
                g.pc = 0x6F39;
                if g.should_yield() { return; }
                continue;
            }
            0x6F33 => {
                g.tick(12); g.set_hl(0xC490);
                g.tick(12); g.set_bc(0x0412);
                g.pc = 0x6F39;
                if g.should_yield() { return; }
            }
            0x6F39 => {
                g.tick(16); g.push16(0x6F3C); g.pc = 0x16F0; return;
            }
            0x6F3C => {
                g.tick(12); g.set_hl(0xCFC3);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCD60);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(4, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xEF; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F4D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F4A;
                if g.should_yield() { return; }
                continue;
            }
            0x6F4A => {
                g.tick(16); g.push16(0x6F4D); g.pc = 0x231C; return;
            }
            0x6F4D => {
                g.tick(12); g.set_hl(0xC119);
                g.tick(8); g.c = 0x0F;
                g.tick(12); g.set_de(0x0010);
                g.pc = 0x6F55;
                if g.should_yield() { return; }
            }
            0x6F55 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F55;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F5D;
                if g.should_yield() { return; }
                continue;
            }
            0x6F5D => {
                g.tick(12); g.set_hl(0xC102);
                g.tick(12); g.set_de(0x0010);
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.pc = 0x6F64;
                if g.should_yield() { return; }
            }
            0x6F64 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F6C;
                    return;
                }
                g.tick(8);
                g.pc = 0x6F69;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_6f69(g: &mut Gb) {
    loop {
        match g.pc {
            0x6F69 => {
                g.tick(8); g.alu_and(0xFC);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x6F6C;
                if g.should_yield() { return; }
            }
            0x6F6C => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F64;
                    return;
                }
                g.tick(8);
                g.pc = 0x6F70;
                if g.should_yield() { return; }
                continue;
            }
            0x6F70 => {
                g.tick(8); g.b = 0x9C;
                g.tick(16); g.push16(0x6F75); g.pc = 0x16A4; return;
            }
            0x6F75 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(16); g.push16(0x6F7B); g.pc = 0x3683; return;
            }
            0x6F7B => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6F80 => {
                g.tick(12); g.a = g.read8(0xD74A);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                g.tick(12); g.set_hl(0xC3AA);
                g.tick(12); g.set_bc(0x0E08);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F93;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F8D;
                if g.should_yield() { return; }
                continue;
            }
            0x6F8D => {
                g.tick(12); g.set_hl(0xC3AA);
                g.tick(12); g.set_bc(0x0C08);
                g.pc = 0x6F93;
                if g.should_yield() { return; }
            }
            0x6F93 => {
                g.tick(16); g.push16(0x6F96); g.pc = 0x16F0; return;
            }
            0x6F96 => {
                g.tick(8); g.a = 0xCB;
                g.tick(12); g.write8(0xCC29, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCC24, g.a);
                g.tick(8); g.a = 0x0B;
                g.tick(12); g.write8(0xCC25, g.a);
                g.tick(12); g.a = g.read8(0xCC2D);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.write8(0xCC2A, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC37, g.a);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC3D4);
                g.tick(12); g.a = g.read8(0xD74A);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                g.tick(8); g.a = 0x06;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6FCB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6FC3;
                if g.should_yield() { return; }
                continue;
            }
            0x6FC3 => {
                g.tick(12); g.set_de(0x7002);
                g.tick(16); g.push16(0x6FC9); g.pc = 0x702B; return;
            }
            0x6FC9 => {
                g.tick(8); g.a = 0x07;
                g.pc = 0x6FCB;
                if g.should_yield() { return; }
            }
            0x6FCB => {
                g.tick(12); g.write8(0xCC28, g.a);
                g.tick(12); g.set_de(0x700A);
                g.tick(16); g.push16(0x6FD4); g.pc = 0x702B; return;
            }
            0x6FD4 => {
                g.tick(12); g.set_de(0x700F);
                g.tick(16); g.push16(0x6FDA); g.pc = 0x702B; return;
            }
            0x6FDA => {
                g.tick(12); g.set_de(0xD157);
                g.tick(16); g.push16(0x6FE0); g.pc = 0x702B; return;
            }
            0x6FE0 => {
                g.tick(12); g.a = g.read8(0xD72D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                g.tick(12); g.set_de(0x7014);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6FED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6FEA;
                if g.should_yield() { return; }
                continue;
            }
            0x6FEA => {
                g.tick(12); g.set_de(0x7019);
                g.pc = 0x6FED;
                if g.should_yield() { return; }
            }
            0x6FED => {
                g.tick(16); g.push16(0x6FF0); g.pc = 0x702B; return;
            }
            0x6FF0 => {
                g.tick(12); g.set_de(0x7024);
                g.tick(16); g.push16(0x6FF6); g.pc = 0x702B; return;
            }
            0x6FF6 => {
                g.tick(12); g.set_de(0x701F);
                g.tick(16); g.push16(0x6FFC); g.pc = 0x1723; return;
            }
            0x6FFC => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x702B => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x702F); g.pc = 0x1723; return;
            }
            0x702F => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0x0028);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7035 => {
                g.tick(12); g.set_hl(0x718D);
                g.tick(16); g.push16(0x703B); g.pc = 0x3C36; return;
            }
            0x703B => {
                g.tick(16); g.push16(0x703E); g.pc = 0x154A; return;
            }
            0x703E => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7048;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7040;
                if g.should_yield() { return; }
                continue;
            }
            0x7040 => {
                g.tick(12); g.a = g.read8(0xD74A);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x7056;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x7048;
                if g.should_yield() { return; }
                continue;
            }
            0x7048 => {
                g.tick(8); g.c = 0x3C;
                g.tick(16); g.push16(0x704D); g.pc = 0x372F; return;
            }
            0x704D => {
                g.tick(12); g.set_hl(0x71A7);
                g.tick(16); g.push16(0x7053); g.pc = 0x3C36; return;
            }
            0x7053 => {
                g.tick(16);
                g.pc = 0x710D;
                return;
            }
            0x7056 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC34, g.a);
                g.tick(8); g.a = 0x5A;
                g.tick(12); g.write8(0xCC47, g.a);
                g.pc = 0x7060;
                if g.should_yield() { return; }
            }
            0x7060 => {
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x708F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7066;
                if g.should_yield() { return; }
                continue;
            }
            0x7066 => {
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x708F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x706A;
                if g.should_yield() { return; }
                continue;
            }
            0x706A => {
                g.tick(8); g.a = 0xFF;
                g.tick(8); g.write8(0xFFAA, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF01, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFAD, g.a);
                g.tick(8); g.a = 0x80;
                g.tick(8); g.write8(0xFF02, g.a);
                g.tick(12); g.a = g.read8(0xCC47);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC47, g.a);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x70FC;
                    return;
                }
                g.tick(8);
                g.pc = 0x7082;
                if g.should_yield() { return; }
                continue;
            }
            0x7082 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF01, g.a);
                g.tick(8); g.a = 0x81;
                g.tick(8); g.write8(0xFF02, g.a);
                g.tick(16); g.push16(0x708D); g.pc = 0x1E64; return;
            }
            0x708D => {
                g.tick(12);
                g.pc = 0x7060;
                if g.should_yield() { return; }
                continue;
            }
            0x708F => {
                g.tick(16); g.push16(0x7092); g.pc = 0x2149; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

