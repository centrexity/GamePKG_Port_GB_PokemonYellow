// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x1E (part 2).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_1e_5863(g: &mut Gb) {
    loop {
        match g.pc {
            0x5863 => {
                g.tick(12); g.a = g.read8(0xCCF7);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5893;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5869;
                if g.should_yield() { return; }
                continue;
            }
            0x5869 => {
                g.tick(12); g.a = g.read8(0xD013);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(16); g.push16(0x5875); g.pc = 0x132F; return;
            }
            0x5875 => {
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x587A); g.pc = 0x3EB4; return;
            }
            0x587A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x587B => {
                g.tick(12); g.a = g.read8(0xCCF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5893;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5881;
                if g.should_yield() { return; }
                continue;
            }
            0x5881 => {
                g.tick(12); g.a = g.read8(0xCFE4);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(16); g.push16(0x588D); g.pc = 0x132F; return;
            }
            0x588D => {
                g.tick(12); g.set_de(0x9000);
                g.tick(16);
                g.pc = 0x143E;
                return;
            }
            0x5893 => {
                g.tick(12); g.set_hl(0xC6E8);
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_bc(0x0310);
                g.tick(16); g.push16(0x589E); g.pc = 0x166E; return;
            }
            0x589E => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0x0194);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12); g.set_de(0x5693);
                g.tick(8); g.c = 0x05;
                g.pc = 0x58A8;
                if g.should_yield() { return; }
            }
            0x58A8 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58A8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58AF;
                if g.should_yield() { return; }
                continue;
            }
            0x58AF => {
                g.tick(16);
                g.pc = 0x5721;
                return;
            }
            0x58B2 => {
                g.tick(16); g.push16(0x58B5); g.pc = 0x5349; return;
            }
            0x58B5 => {
                g.tick(16); g.push16(0x58B8); g.pc = 0x57AF; return;
            }
            0x58B8 => {
                g.tick(16);
                g.pc = 0x5456;
                return;
            }
            0x58BB => {
                g.tick(8); g.c = 0x05;
                g.pc = 0x58BD;
                if g.should_yield() { return; }
            }
            0x58BD => {
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x58C1); g.pc = 0x5331; return;
            }
            0x58C1 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58BD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58C5;
                if g.should_yield() { return; }
                continue;
            }
            0x58C5 => {
                g.tick(16);
                g.pc = 0x5456;
                return;
            }
            0x58C8 => {
                g.tick(12); g.a = g.read8(0xCFE4);
                g.tick(12); g.write8(0xCEEA, g.a);
                g.tick(12); g.a = g.read8(0xD013);
                g.tick(12); g.write8(0xCEE9, g.a);
                g.pc = 0x58D4;
                if g.should_yield() { return; }
            }
            0x58D4 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58F1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58D9;
                if g.should_yield() { return; }
                continue;
            }
            0x58D9 => {
                g.tick(12); g.a = g.read8(0xCEE9);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD0A9, g.a);
                g.tick(16); g.push16(0x58E9); g.pc = 0x132F; return;
            }
            0x58E9 => {
                g.tick(12); g.set_hl(0xC3AC);
                g.tick(16); g.push16(0x58EF); g.pc = 0x1149; return;
            }
            0x58EF => {
                g.tick(12);
                g.pc = 0x5914;
                if g.should_yield() { return; }
                continue;
            }
            0x58F1 => {
                g.tick(12); g.a = g.read8(0xCFD8);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCEEA);
                g.tick(12); g.write8(0xCFD8, g.a);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(16); g.push16(0x5901); g.pc = 0x132F; return;
            }
            0x5901 => {
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x5906); g.pc = 0x3EB4; return;
            }
            0x5906 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x590A); g.pc = 0x599E; return;
            }
            0x590A => {
                g.tick(16); g.push16(0x590D); g.pc = 0x597C; return;
            }
            0x590D => {
                g.tick(16); g.push16(0x5910); g.pc = 0x5C0A; return;
            }
            0x5910 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCFD8, g.a);
                g.pc = 0x5914;
                if g.should_yield() { return; }
            }
            0x5914 => {
                g.tick(8); g.b = 0x01;
                g.tick(16);
                g.pc = 0x3E05;
                return;
            }
            0x5919 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0x595D);
                g.tick(16); g.push16(0x5922); g.pc = 0x51C0; return;
            }
            0x5922 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16);
                g.pc = 0x3DDB;
                return;
            }
            0x5929 => {
                g.tick(12); g.set_hl(0xCCF7);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5934;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5931;
                if g.should_yield() { return; }
                continue;
            }
            0x5931 => {
                g.tick(12); g.set_hl(0xCCF3);
                g.pc = 0x5934;
                if g.should_yield() { return; }
            }
            0x5934 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x593C;
                    return;
                }
                g.tick(8);
                g.pc = 0x5938;
                if g.should_yield() { return; }
                continue;
            }
            0x5938 => {
                g.tick(16); g.push16(0x593B); g.pc = 0x566E; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_593b(g: &mut Gb) {
    loop {
        match g.pc {
            0x593B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x593C => {
                g.tick(16); g.push16(0x593F); g.pc = 0x5441; return;
            }
            0x593F => {
                g.tick(16); g.push16(0x5942); g.pc = 0x5456; return;
            }
            0x5942 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5943 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(16); g.push16(0x594B); g.pc = 0x420B; return;
            }
            0x594B => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.write8(0xD080, g.a);
                g.tick(12); g.set_hl(0xC300);
                g.pc = 0x5955;
                if g.should_yield() { return; }
            }
            0x5955 => {
                g.tick(16); g.push16(0x5958); g.pc = 0x53C3; return;
            }
            0x5958 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5955;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x595B;
                if g.should_yield() { return; }
                continue;
            }
            0x595B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x595D => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5966;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5962;
                if g.should_yield() { return; }
                continue;
            }
            0x5962 => {
                g.tick(8); g.a = 0x0C;
                g.tick(12);
                g.pc = 0x5968;
                if g.should_yield() { return; }
                continue;
            }
            0x5966 => {
                g.tick(8); g.a = 0x65;
                g.pc = 0x5968;
                if g.should_yield() { return; }
            }
            0x5968 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12); g.set_bc(0x0707);
                g.tick(16); g.push16(0x5978); g.pc = 0x1692; return;
            }
            0x5978 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x597C => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5986;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5982;
                if g.should_yield() { return; }
                continue;
            }
            0x5982 => {
                g.tick(8); g.a = 0x65;
                g.tick(12);
                g.pc = 0x5988;
                if g.should_yield() { return; }
                continue;
            }
            0x5986 => {
                g.tick(8); g.a = 0x0C;
                g.pc = 0x5988;
                if g.should_yield() { return; }
            }
            0x5988 => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.a = 0x07;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x599C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5995;
                if g.should_yield() { return; }
                continue;
            }
            0x5995 => {
                g.tick(12); g.set_de(0x0014);
                g.pc = 0x5998;
                if g.should_yield() { return; }
            }
            0x5998 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5998;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x599C;
                if g.should_yield() { return; }
                continue;
            }
            0x599C => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x599E => {
                g.tick(12); g.set_hl(0x5C46);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59B7 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59B7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59BD;
                if g.should_yield() { return; }
                continue;
            }
            0x59BD => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59BE => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59BE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59C4;
                if g.should_yield() { return; }
                continue;
            }
            0x59C4 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59C5 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x59C9); g.pc = 0x59CB; return;
            }
            0x59C9 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59CB => {
                g.tick(12); g.set_hl(0x5A18);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16); g.push16(0x59D9); g.pc = 0x5A09; return;
            }
            0x59D9 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x59FF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59DB;
                if g.should_yield() { return; }
                continue;
            }
            0x59DB => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59E5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59E0;
                if g.should_yield() { return; }
                continue;
            }
            0x59E0 => {
                g.tick(12); g.a = g.read8(0xD013);
                g.tick(12);
                g.pc = 0x59E8;
                if g.should_yield() { return; }
                continue;
            }
            0x59E5 => {
                g.tick(12); g.a = g.read8(0xCFE4);
                g.pc = 0x59E8;
                if g.should_yield() { return; }
            }
            0x59E8 => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x59EC); g.pc = 0x11A5; return;
            }
            0x59EC => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xC0F1);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(12); g.write8(0xC0F1, g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xC0F2);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(12); g.write8(0xC0F2, g.a);
                g.tick(12);
                g.pc = 0x5A07;
                return;
            }
            0x59FF => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xC0F1, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xC0F2, g.a);
                g.pc = 0x5A07;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_5a07(g: &mut Gb) {
    loop {
        match g.pc {
            0x5A07 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A09 => {
                g.tick(12); g.a = g.read8(0xD07B);
                g.tick(8); g.alu_cp(0x2D);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A16;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5A10;
                if g.should_yield() { return; }
                continue;
            }
            0x5A10 => {
                g.tick(8); g.alu_cp(0x2E);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A16;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5A14;
                if g.should_yield() { return; }
                continue;
            }
            0x5A14 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A16 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5C0A => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = 0x31;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C12;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C11;
                if g.should_yield() { return; }
                continue;
            }
            0x5C11 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x5C12;
                if g.should_yield() { return; }
            }
            0x5C12 => {
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(12);
                g.pc = 0x5C27;
                if g.should_yield() { return; }
                continue;
            }
            0x5C16 => {
                g.tick(16); g.push16(0x5C19); g.pc = 0x3ED7; return;
            }
            0x5C19 => {
                g.tick(12); g.a = g.read8(0xCD6C);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C24;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C1F;
                if g.should_yield() { return; }
                continue;
            }
            0x5C1F => {
                g.tick(12); g.set_de(0x5C5E);
                g.tick(12);
                g.pc = 0x5C27;
                if g.should_yield() { return; }
                continue;
            }
            0x5C24 => {
                g.tick(12); g.set_de(0x5C77);
                g.pc = 0x5C27;
                if g.should_yield() { return; }
            }
            0x5C27 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.pc = 0x5C2A;
                if g.should_yield() { return; }
            }
            0x5C2A => {
                g.tick(8); g.push16(g.hl());
                g.pc = 0x5C2B;
                if g.should_yield() { return; }
            }
            0x5C2B => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x5C30;
                if g.should_yield() { return; }
            }
            0x5C30 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C30;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C37;
                if g.should_yield() { return; }
                continue;
            }
            0x5C37 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0014);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C2B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C40;
                if g.should_yield() { return; }
                continue;
            }
            0x5C40 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5DD0 => {
                g.tick(12); g.a = g.read8(0xCC79);
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(16); g.push16(0x5DD8); g.pc = 0x3040; return;
            }
            0x5DD8 => {
                g.tick(8); g.d = 0x37;
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD08A, g.a);
                g.tick(16);
                g.pc = 0x5DEF;
                if g.should_yield() { return; }
                continue;
            }
            0x5DE2 => {
                g.tick(8); g.d = 0x71;
                g.tick(8); g.a = 0x14;
                g.tick(12); g.write8(0xD08A, g.a);
                g.tick(16); g.push16(0x5DEC); g.pc = 0x5DEF; return;
            }
            0x5DEC => {
                g.tick(16);
                g.pc = 0x0082;
                return;
            }
            0x5DEF => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x5DF5); g.pc = 0x5943; return;
            }
            0x5DF5 => {
                g.tick(16); g.push16(0x5DF8); g.pc = 0x5EB3; return;
            }
            0x5DF8 => {
                g.tick(16); g.push16(0x5DFB); g.pc = 0x5EDB; return;
            }
            0x5DFB => {
                g.tick(12); g.set_hl(0xC300);
                g.tick(8); g.write8(g.hl(), 0x00);
                g.pc = 0x5E00;
                if g.should_yield() { return; }
            }
            0x5E00 => {
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(12); g.set_de(0x0000);
                g.tick(12); g.a = g.read8(0xD08A);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x5E0A;
                if g.should_yield() { return; }
            }
            0x5E0A => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(16); g.push16(0x5E14); g.pc = 0x5E9F; return;
            }
            0x5E14 => {
                g.tick(16); g.push16(0x5E17); g.pc = 0x5E33; return;
            }
            0x5E17 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.set_hl(0x0004);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xD089);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E0A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E27;
                if g.should_yield() { return; }
                continue;
            }
            0x5E27 => {
                g.tick(16); g.push16(0x5E2A); g.pc = 0x3DDB; return;
            }
            0x5E2A => {
                g.tick(12); g.set_hl(0xC300);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x68);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E00;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E32;
                if g.should_yield() { return; }
                continue;
            }
            0x5E32 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E33 => {
                g.tick(12); g.set_hl(0xC300);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xDEF4, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_cp(0x70);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5E45;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E43;
                if g.should_yield() { return; }
                continue;
            }
            0x5E43 => {
                g.tick(8); g.a = 0xA0;
                g.pc = 0x5E45;
                if g.should_yield() { return; }
            }
            0x5E45 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x28);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5E51;
                    return;
                }
                g.tick(8);
                g.pc = 0x5E4A;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_5e4a(g: &mut Gb) {
    loop {
        match g.pc {
            0x5E4A => {
                g.tick(12); g.a = g.read8(0xDEF4);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xDEF4, g.a);
                g.pc = 0x5E51;
                if g.should_yield() { return; }
            }
            0x5E51 => {
                g.tick(12); g.a = g.read8(0xD089);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_de(0x5E96);
                g.tick(8); g.alu_and(0x7F);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5E5E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E5D;
                if g.should_yield() { return; }
                continue;
            }
            0x5E5D => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x5E5E;
                if g.should_yield() { return; }
            }
            0x5E5E => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_and(0x80);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E79;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E64;
                if g.should_yield() { return; }
                continue;
            }
            0x5E64 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x58);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5E75;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E6B;
                if g.should_yield() { return; }
                continue;
            }
            0x5E6B => {
                g.tick(12); g.a = g.read8(0xDEF4);
                g.tick(8); g.alu_add(0x02);
                g.tick(8); g.alu_and(0x03);
                g.tick(12); g.write8(0xDEF4, g.a);
                g.pc = 0x5E75;
                if g.should_yield() { return; }
            }
            0x5E75 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12);
                g.pc = 0x5E8F;
                if g.should_yield() { return; }
                continue;
            }
            0x5E79 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x58);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5E8C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E82;
                if g.should_yield() { return; }
                continue;
            }
            0x5E82 => {
                g.tick(12); g.a = g.read8(0xDEF4);
                g.tick(8); g.alu_add(0x02);
                g.tick(8); g.alu_and(0x03);
                g.tick(12); g.write8(0xDEF4, g.a);
                g.pc = 0x5E8C;
                if g.should_yield() { return; }
            }
            0x5E8C => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.a = 0x20;
                g.pc = 0x5E8F;
                if g.should_yield() { return; }
            }
            0x5E8F => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xDEF4);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E9F => {
                g.tick(12); g.a = g.read8(0xD089);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_and(0x7F);
                g.tick(8); g.alu_cp(0x09);
                g.tick(4); let v_t = g.b; g.a = v_t;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EAF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EAB;
                if g.should_yield() { return; }
                continue;
            }
            0x5EAB => {
                g.tick(8); g.alu_and(0x80);
                g.tick(8); g.alu_xor(0x80);
                g.pc = 0x5EAF;
                if g.should_yield() { return; }
            }
            0x5EAF => {
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EB3 => {
                g.tick(12); g.set_hl(0xC301);
                g.tick(12); g.set_de(0x5EC7);
                g.tick(12); g.a = g.read8(0xD08A);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x5EBD;
                if g.should_yield() { return; }
            }
            0x5EBD => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EBD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EC6;
                if g.should_yield() { return; }
                continue;
            }
            0x5EC6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EDB => {
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(12); g.set_de(0x5EEC);
                g.tick(12); g.a = g.read8(0xD08A);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x5EE5;
                if g.should_yield() { return; }
            }
            0x5EE5 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EE5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EEB;
                if g.should_yield() { return; }
                continue;
            }
            0x5EEB => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F00 => {
                g.tick(12); g.set_de(0x9310);
                g.tick(12); g.set_hl(0x8000);
                g.tick(12); g.set_bc(0x0031);
                g.tick(16); g.push16(0x5F0C); g.pc = 0x15FE; return;
            }
            0x5F0C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(12); g.set_hl(0x9800);
                g.tick(16); g.push16(0x5F15); g.pc = 0x5FAE; return;
            }
            0x5F15 => {
                g.tick(8); g.a = 0x90;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(12); g.set_hl(0x9B20);
                g.tick(16); g.push16(0x5F1F); g.pc = 0x5FAE; return;
            }
            0x5F1F => {
                g.tick(8); g.a = g.read8(0xFFFE);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5F2E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F24;
                if g.should_yield() { return; }
                continue;
            }
            0x5F24 => {
                g.tick(8); g.c = 0x0D;
                g.tick(8); g.b = 0x2F;
                g.tick(12); g.set_hl(0x7450);
                g.tick(16); g.push16(0x5F2E); g.pc = 0x3E84; return;
            }
            0x5F2E => {
                g.tick(8); g.a = 0x38;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(16); g.push16(0x5F35); g.pc = 0x5397; return;
            }
            0x5F35 => {
                g.tick(12); g.set_hl(0x9800);
                g.tick(16); g.push16(0x5F3B); g.pc = 0x5FAE; return;
            }
            0x5F3B => {
                g.tick(16); g.push16(0x5F3E); g.pc = 0x595D; return;
            }
            0x5F3E => {
                g.tick(16); g.push16(0x5F41); g.pc = 0x3DDB; return;
            }
            0x5F41 => {
                g.tick(12); g.set_de(0x0208);
                g.tick(16); g.push16(0x5F47); g.pc = 0x5F8A; return;
            }
            0x5F47 => {
                g.tick(16); g.push16(0x5F4A); g.pc = 0x5456; return;
            }
            0x5F4A => {
                g.tick(16); g.push16(0x5F4D); g.pc = 0x0082; return;
            }
            0x5F4D => {
                g.tick(8); g.a = 0x90;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(12); g.set_hl(0x9C00);
                g.tick(16); g.push16(0x5F57); g.pc = 0x5FAE; return;
            }
            0x5F57 => {
                g.tick(8); g.a = g.read8(0xFFFE);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5F66;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F5C;
                if g.should_yield() { return; }
                continue;
            }
            0x5F5C => {
                g.tick(8); g.c = 0x0B;
                g.tick(8); g.b = 0x2F;
                g.tick(12); g.set_hl(0x7450);
                g.tick(16); g.push16(0x5F66); g.pc = 0x3E84; return;
            }
            0x5F66 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(16); g.push16(0x5F6C); g.pc = 0x370F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_5f6c(g: &mut Gb) {
    loop {
        match g.pc {
            0x5F6C => {
                g.tick(12); g.set_hl(0x9800);
                g.tick(16); g.push16(0x5F72); g.pc = 0x5FAE; return;
            }
            0x5F72 => {
                g.tick(16); g.push16(0x5F75); g.pc = 0x371B; return;
            }
            0x5F75 => {
                g.tick(12); g.set_hl(0x9C00);
                g.tick(16);
                g.pc = 0x5FAE;
                if g.should_yield() { return; }
                continue;
            }
            0x5F7B => {
                g.tick(16); g.push16(0x5F7E); g.pc = 0x3ED7; return;
            }
            0x5F7E => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x5F86); g.pc = 0x599E; return;
            }
            0x5F86 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16);
                g.pc = 0x5C2A;
                return;
            }
            0x5F8A => {
                g.tick(8); g.a = g.read8(0xFFAE);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.pc = 0x5F8F;
                if g.should_yield() { return; }
            }
            0x5F8F => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x5F9A); g.pc = 0x372F; return;
            }
            0x5F9A => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x5FA5); g.pc = 0x372F; return;
            }
            0x5FA5 => {
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5F8F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FA8;
                if g.should_yield() { return; }
                continue;
            }
            0x5FA8 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5FAE => {
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.write8(0xFFBD, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.write8(0xFFBC, g.a);
                g.tick(16);
                g.pc = 0x3DDB;
                return;
            }
            0x5FB7 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FF6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FBE;
                if g.should_yield() { return; }
                continue;
            }
            0x5FBE => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_and(0xF0);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(12); g.set_hl(0x5FF1);
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0x04);
                g.tick(8); g.b = 0xC1;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FE1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FD9;
                if g.should_yield() { return; }
                continue;
            }
            0x5FD9 => {
                g.tick(8); g.alu_cp(0x03);
                g.tick(8); g.b = 0xC5;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FE1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FDF;
                if g.should_yield() { return; }
                continue;
            }
            0x5FDF => {
                g.tick(8); g.b = 0xC6;
                g.pc = 0x5FE1;
                if g.should_yield() { return; }
            }
            0x5FE1 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.pc = 0x5FE2;
                if g.should_yield() { return; }
            }
            0x5FE2 => {
                g.tick(12); g.write8(0xD07B, g.a);
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x5FEA); g.pc = 0x4124; return;
            }
            0x5FEA => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FE2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FF0;
                if g.should_yield() { return; }
                continue;
            }
            0x5FF0 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5FF6 => {
                g.tick(8); g.a = 0xC1;
                g.tick(12); g.write8(0xD07B, g.a);
                g.tick(16); g.push16(0x5FFE); g.pc = 0x4124; return;
            }
            0x5FFE => {
                g.tick(8); g.a = 0x95;
                g.tick(16); g.push16(0x6003); g.pc = 0x2238; return;
            }
            0x6003 => {
                g.tick(8); g.a = 0xC4;
                g.tick(12); g.write8(0xD07B, g.a);
                g.tick(16);
                g.pc = 0x4124;
                return;
            }
            0x600B => {
                g.tick(16); g.push16(0x600E); g.pc = 0x373E; return;
            }
            0x600E => {
                g.tick(12); g.a = g.read8(0xD05A);
                g.tick(8); g.alu_and(0x7F);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6014;
                if g.should_yield() { return; }
                continue;
            }
            0x6014 => {
                g.tick(8); g.alu_cp(0x0A);
                g.tick(8); g.a = 0x20;
                g.tick(8); g.b = 0x30;
                g.tick(8); g.c = 0xA6;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x602C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x601E;
                if g.should_yield() { return; }
                continue;
            }
            0x601E => {
                g.tick(8); g.a = 0xE0;
                g.tick(8); g.b = 0xFF;
                g.tick(8); g.c = 0xB0;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x602C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6026;
                if g.should_yield() { return; }
                continue;
            }
            0x6026 => {
                g.tick(8); g.a = 0x50;
                g.tick(8); g.b = 0x01;
                g.tick(8); g.c = 0xA7;
                g.pc = 0x602C;
                if g.should_yield() { return; }
            }
            0x602C => {
                g.tick(12); g.write8(0xC0F1, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xC0F2, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(16);
                g.pc = 0x2238;
                return;
            }
            0x6037 => {
                g.tick(12); g.a = g.read8(0xCD4D);
                g.tick(8); g.alu_cp(0x52);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x606C;
                    return;
                }
                g.tick(8);
                g.pc = 0x603E;
                if g.should_yield() { return; }
                continue;
            }
            0x603E => {
                g.tick(8); g.c = 0x08;
                g.pc = 0x6040;
                if g.should_yield() { return; }
            }
            0x6040 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xC391);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x604E); g.pc = 0x53F1; return;
            }
            0x604E => {
                g.tick(12); g.set_hl(0xC399);
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x605B); g.pc = 0x53F1; return;
            }
            0x605B => {
                g.tick(8); g.a = g.read8(0xFF49);
                g.tick(8); g.alu_xor(0x64);
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x6064); g.pc = 0x3061; return;
            }
            0x6064 => {
                g.tick(16); g.push16(0x6067); g.pc = 0x1E64; return;
            }
            0x6067 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6040;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x606B;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_606b(g: &mut Gb) {
    loop {
        match g.pc {
            0x606B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x606C => {
                g.tick(8); g.c = 0x02;
                g.pc = 0x606E;
                if g.should_yield() { return; }
            }
            0x606E => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.c = 0x08;
                g.tick(16); g.push16(0x6074); g.pc = 0x6091; return;
            }
            0x6074 => {
                g.tick(16); g.push16(0x6077); g.pc = 0x60D7; return;
            }
            0x6077 => {
                g.tick(8); g.c = 0x08;
                g.tick(16); g.push16(0x607C); g.pc = 0x6091; return;
            }
            0x607C => {
                g.tick(16); g.push16(0x607F); g.pc = 0x60D7; return;
            }
            0x607F => {
                g.tick(12); g.set_hl(0xC390);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(8); g.c = 0x04;
                g.tick(16); g.push16(0x608C); g.pc = 0x540A; return;
            }
            0x608C => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x606E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6090;
                if g.should_yield() { return; }
                continue;
            }
            0x6090 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6091 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xC391);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(8); g.c = 0x01;
                g.tick(16); g.push16(0x609F); g.pc = 0x53F1; return;
            }
            0x609F => {
                g.tick(12); g.set_hl(0xC395);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(8); g.c = 0x01;
                g.tick(16); g.push16(0x60AC); g.pc = 0x53F1; return;
            }
            0x60AC => {
                g.tick(12); g.set_hl(0xC399);
                g.tick(8); g.a = 0xFE;
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(8); g.c = 0x01;
                g.tick(16); g.push16(0x60B9); g.pc = 0x53F1; return;
            }
            0x60B9 => {
                g.tick(12); g.set_hl(0xC39D);
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(8); g.c = 0x01;
                g.tick(16); g.push16(0x60C6); g.pc = 0x53F1; return;
            }
            0x60C6 => {
                g.tick(8); g.a = g.read8(0xFF49);
                g.tick(8); g.alu_xor(0x64);
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x60CF); g.pc = 0x3061; return;
            }
            0x60CF => {
                g.tick(16); g.push16(0x60D2); g.pc = 0x1E64; return;
            }
            0x60D2 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6091;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60D6;
                if g.should_yield() { return; }
                continue;
            }
            0x60D6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x60D7 => {
                g.tick(12); g.set_hl(0xC390);
                g.tick(12); g.set_de(0xCEE9);
                g.tick(12); g.set_bc(0x0008);
                g.tick(16); g.push16(0x60E3); g.pc = 0x00B1; return;
            }
            0x60E3 => {
                g.tick(12); g.set_hl(0xC398);
                g.tick(12); g.set_de(0xC390);
                g.tick(12); g.set_bc(0x0008);
                g.tick(16); g.push16(0x60EF); g.pc = 0x00B1; return;
            }
            0x60EF => {
                g.tick(12); g.set_hl(0xCEE9);
                g.tick(12); g.set_de(0xC398);
                g.tick(12); g.set_bc(0x0008);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x60FB => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD50, g.a);
                g.tick(12); g.a = g.read8(0xCFCA);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(8); g.a = 0xE4;
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x6110); g.pc = 0x3061; return;
            }
            0x6110 => {
                g.tick(16); g.push16(0x6113); g.pc = 0x616D; return;
            }
            0x6113 => {
                g.tick(8); g.b = 0x03;
                g.tick(12); g.set_hl(0x6ED5);
                g.tick(16); g.push16(0x611B); g.pc = 0x3E84; return;
            }
            0x611B => {
                g.tick(8); g.c = 0x08;
                g.pc = 0x611D;
                if g.should_yield() { return; }
            }
            0x611D => {
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x6121); g.pc = 0x613F; return;
            }
            0x6121 => {
                g.tick(12); g.set_bc(0x6128);
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.c = 0x04;
                g.tick(4); g.pc = g.hl(); return;
            }
            0x6128 => {
                g.tick(8); g.a = g.read8(0xFF49);
                g.tick(8); g.alu_xor(0x64);
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x6131); g.pc = 0x3061; return;
            }
            0x6131 => {
                g.tick(16); g.push16(0x6134); g.pc = 0x3DDB; return;
            }
            0x6134 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x611D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6138;
                if g.should_yield() { return; }
                continue;
            }
            0x6138 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16);
                g.pc = 0x07D7;
                return;
            }
            0x613F => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(12); g.set_hl(0x615D);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xC390);
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x616D => {
                g.tick(12); g.set_hl(0x8FC0);
                g.tick(8); g.c = 0x04;
                g.pc = 0x6172;
                if g.should_yield() { return; }
            }
            0x6172 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x6177); g.pc = 0x6181; return;
            }
            0x6177 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0010);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6172;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6180;
                if g.should_yield() { return; }
                continue;
            }
            0x6180 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6181 => {
                g.tick(12); g.set_de(0x618A);
                g.tick(12); g.set_bc(0x1E01);
                g.tick(16);
                g.pc = 0x15FE;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_63be(g: &mut Gb) {
    loop {
        match g.pc {
            0x63BE => {
                g.tick(12); g.write8(0x0100, (g.sp & 0xFF) as u8); g.write8(0x0101, (g.sp >> 8) as u8);
                g.tick(8); g.push16(0x63C2); g.pc = 0x0038; return;
            }
            0x63C2 => {
                g.tick(12); g.write8(0x0301, (g.sp & 0xFF) as u8); g.write8(0x0302, (g.sp >> 8) as u8);
                g.tick(8); g.push16(0x63C6); g.pc = 0x0038; return;
            }
            0x63C6 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(12); g.set_bc(0x0205);
                g.tick(12); g.set_bc(0x04FF);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(8); g.push16(0x63D4); g.pc = 0x0038; return;
            }
            0x63CD => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(8); g.push16(0x63D4); g.pc = 0x0038; return;
            }
            0x63D4 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.push16(0x63D8); g.pc = 0x0038; return;
            }
            0x63D8 => {
                g.tick(12); g.write8(0x0100, (g.sp & 0xFF) as u8); g.write8(0x0101, (g.sp >> 8) as u8);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4);
                g.tick(8); g.push16(0x63DF); g.pc = 0x0038; return;
            }
            0x63DF => {
                g.tick(8); g.b = 0x06;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.push16(0x63E4); g.pc = 0x0038; return;
            }
            0x63E4 => {
                g.tick(12); g.set_de(0x06FF);
                g.tick(4); g.op_rlca();
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); g.do_stop(); g.pc = 0x63EB; return;
            }
            0x63E6 => {
                g.tick(8); g.b = 0x07;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); g.do_stop(); g.pc = 0x63EB; return;
            }
            0x63EB => {
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(8); g.push16(0x63ED); g.pc = 0x0038; return;
            }
            0x63ED => {
                g.tick(8); g.b = 0x08;
                g.tick(4); g.write8(g.bc(), g.a);
                g.pc = 0x63F0;
                return;
            }
            0x6423 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(12); g.set_de(0xDB10);
                g.tick(8); g.push16(0x6428); g.pc = 0x0038; return;
            }
            0x6428 => {
                g.tick(8); g.push16(0x6429); g.pc = 0x0038; return;
            }
            0x6429 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.pc = 0x642C;
                return;
            }
            0x7B83 => {
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7B86; return;
            }
            0x7B86 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7B88;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7B88;
                if g.should_yield() { return; }
                continue;
            }
            0x7B88 => {
                g.tick(12);
                g.pc = 0x7BAE;
                if g.should_yield() { return; }
                continue;
            }
            0x7BAE => {
                g.tick(4); let v_t = g.e; g.b = v_t;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7BB9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7BB1;
                if g.should_yield() { return; }
                continue;
            }
            0x7BB1 => {
                g.tick(4);
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4);
                g.tick(12); g.write8(0x4308, (g.sp & 0xFF) as u8); g.write8(0x4309, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(12); g.write8(0x0000, (g.sp & 0xFF) as u8); g.write8(0x0001, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(4);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(12); g.write8(0x0049, (g.sp & 0xFF) as u8); g.write8(0x004A, (g.sp >> 8) as u8);
                g.tick(12);
                g.pc = 0x7BC3;
                if g.should_yield() { return; }
                continue;
            }
            0x7BB9 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(12); g.write8(0x0049, (g.sp & 0xFF) as u8); g.write8(0x004A, (g.sp >> 8) as u8);
                g.tick(12);
                g.pc = 0x7BC3;
                if g.should_yield() { return; }
                continue;
            }
            0x7BC3 => {
                g.tick(4);
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7BC7; return;
            }
            0x7BC7 => {
                g.tick(4);
                g.tick(4);
                g.tick(12); g.write8(0x4300, (g.sp & 0xFF) as u8); g.write8(0x4301, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(12); g.write8(0x4308, (g.sp & 0xFF) as u8); g.write8(0x4309, (g.sp >> 8) as u8);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7BE2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7BD2;
                if g.should_yield() { return; }
                continue;
            }
            0x7BD2 => {
                g.tick(4);
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7BD7; return;
            }
            0x7BD7 => {
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(12);
                g.pc = 0x7BE2;
                if g.should_yield() { return; }
                continue;
            }
            0x7BE2 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); g.do_stop(); g.pc = 0x7BE5; return;
            }
            0x7BE5 => {
                g.tick(4);
                g.tick(12); g.write8(0x4300, (g.sp & 0xFF) as u8); g.write8(0x4301, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(4);
                g.tick(12); g.write8(0x2043, (g.sp & 0xFF) as u8); g.write8(0x2044, (g.sp >> 8) as u8);
                g.tick(4); g.do_stop(); g.pc = 0x7BF0; return;
            }
            0x7BF0 => {
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7BF4; return;
            }
            0x7BF4 => {
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12); g.write8(0x0043, (g.sp & 0xFF) as u8); g.write8(0x0044, (g.sp >> 8) as u8);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); g.do_stop(); g.pc = 0x7BFD; return;
            }
            0x7BFD => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7C0B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7BFF;
                if g.should_yield() { return; }
                continue;
            }
            0x7BFF => {
                g.tick(12); g.write8(0x4043, (g.sp & 0xFF) as u8); g.write8(0x4044, (g.sp >> 8) as u8);
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); g.do_stop(); g.pc = 0x7C05; return;
            }
            0x7C05 => {
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); g.op_rrca();
                g.tick(4);
                g.tick(12); g.write8(0x0049, (g.sp & 0xFF) as u8); g.write8(0x004A, (g.sp >> 8) as u8);
                g.pc = 0x7C0B;
                if g.should_yield() { return; }
            }
            0x7C0B => {
                g.tick(12); g.write8(0x4910, (g.sp & 0xFF) as u8); g.write8(0x4911, (g.sp >> 8) as u8);
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7C11;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7C11;
                if g.should_yield() { return; }
                continue;
            }
            0x7C11 => {
                g.tick(4);
                g.tick(4);
                g.tick(12); g.write8(0x4300, (g.sp & 0xFF) as u8); g.write8(0x4301, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(12); g.write8(0x4308, (g.sp & 0xFF) as u8); g.write8(0x4309, (g.sp >> 8) as u8);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7C2C;
                    return;
                }
                g.tick(8);
                g.pc = 0x7C1C;
                if g.should_yield() { return; }
                continue;
            }
            0x7C1C => {
                g.tick(4);
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7C21; return;
            }
            0x7C21 => {
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); g.do_stop(); g.pc = 0x7C25; return;
            }
            0x7C25 => {
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7C29; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_7c29(g: &mut Gb) {
    loop {
        match g.pc {
            0x7C29 => {
                g.tick(4); let v_t = g.e; g.b = v_t;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7C44;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7C2C;
                if g.should_yield() { return; }
                continue;
            }
            0x7C2C => {
                g.tick(4); g.do_stop(); g.pc = 0x7C2E; return;
            }
            0x7C2E => {
                g.tick(4);
                g.tick(12);
                g.pc = 0x7C49;
                if g.should_yield() { return; }
                continue;
            }
            0x7C44 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x7C49;
                if g.should_yield() { return; }
            }
            0x7C49 => {
                g.tick(4); g.do_stop(); g.pc = 0x7C4B; return;
            }
            0x7C4B => {
                g.tick(4);
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7C98;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7C4F;
                if g.should_yield() { return; }
                continue;
            }
            0x7C4F => {
                g.tick(4);
                g.tick(4);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7C9C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7C53;
                if g.should_yield() { return; }
                continue;
            }
            0x7C53 => {
                g.tick(4);
                g.tick(12); g.write8(0x0000, (g.sp & 0xFF) as u8); g.write8(0x0001, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7C5C; return;
            }
            0x7C5C => {
                g.tick(4);
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7CA9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7C60;
                if g.should_yield() { return; }
                continue;
            }
            0x7C60 => {
                g.tick(4);
                g.tick(4);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7CAD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7C64;
                if g.should_yield() { return; }
                continue;
            }
            0x7C64 => {
                g.tick(4);
                g.tick(12); g.write8(0x4908, (g.sp & 0xFF) as u8); g.write8(0x4909, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(12); g.write8(0x4918, (g.sp & 0xFF) as u8); g.write8(0x4919, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(12); g.write8(0x4928, (g.sp & 0xFF) as u8); g.write8(0x4929, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(12); g.write8(0x4938, (g.sp & 0xFF) as u8); g.write8(0x4939, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7C7D; return;
            }
            0x7C7D => {
                g.tick(4);
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7CCA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7C81;
                if g.should_yield() { return; }
                continue;
            }
            0x7C81 => {
                g.tick(4);
                g.tick(4);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7CCE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7C85;
                if g.should_yield() { return; }
                continue;
            }
            0x7C85 => {
                g.tick(4);
                g.tick(12); g.write8(0x4908, (g.sp & 0xFF) as u8); g.write8(0x4909, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(12); g.write8(0x4918, (g.sp & 0xFF) as u8); g.write8(0x4919, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(12); g.write8(0x4928, (g.sp & 0xFF) as u8); g.write8(0x4929, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(12); g.write8(0x4938, (g.sp & 0xFF) as u8); g.write8(0x4939, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7C98; return;
            }
            0x7C98 => {
                g.tick(4);
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7C9C; return;
            }
            0x7C9C => {
                g.tick(4);
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7CA0; return;
            }
            0x7CA0 => {
                g.tick(4);
                g.pc = 0x7CA1;
                if g.should_yield() { return; }
            }
            0x7CA1 => {
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7CA4; return;
            }
            0x7CA4 => {
                g.tick(4);
                g.tick(4);
                g.tick(4); g.op_rrca();
                g.tick(4);
                g.tick(4);
                g.pc = 0x7CA9;
                if g.should_yield() { return; }
            }
            0x7CA9 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7CAE; return;
            }
            0x7CAD => {
                g.tick(4);
                g.pc = 0x7CAE;
                if g.should_yield() { return; }
            }
            0x7CAE => {
                g.tick(4);
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7CFB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7CB2;
                if g.should_yield() { return; }
                continue;
            }
            0x7CB2 => {
                g.tick(4);
                g.tick(4);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7CFF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7CB6;
                if g.should_yield() { return; }
                continue;
            }
            0x7CB6 => {
                g.tick(4);
                g.tick(12); g.write8(0x4908, (g.sp & 0xFF) as u8); g.write8(0x4909, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(12); g.write8(0x4918, (g.sp & 0xFF) as u8); g.write8(0x4919, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(12); g.write8(0x4928, (g.sp & 0xFF) as u8); g.write8(0x4929, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(12); g.write8(0x4938, (g.sp & 0xFF) as u8); g.write8(0x4939, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7CC9; return;
            }
            0x7CC9 => {
                g.tick(4);
                g.pc = 0x7CCA;
                if g.should_yield() { return; }
            }
            0x7CCA => {
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7CCD; return;
            }
            0x7CCD => {
                g.tick(4);
                g.pc = 0x7CCE;
                if g.should_yield() { return; }
            }
            0x7CCE => {
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7CD1; return;
            }
            0x7CD1 => {
                g.tick(4);
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7CD5; return;
            }
            0x7CD5 => {
                g.tick(4);
                g.tick(4);
                g.tick(12);
                g.pc = 0x7CE1;
                if g.should_yield() { return; }
                continue;
            }
            0x7CE1 => {
                g.tick(4);
                g.tick(4);
                g.tick(12);
                g.pc = 0x7D1D;
                return;
            }
            0x7CFB => {
                g.tick(4);
                g.tick(4);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7D26;
                    return;
                }
                g.tick(8);
                g.pc = 0x7CFF;
                if g.should_yield() { return; }
                continue;
            }
            0x7CFF => {
                g.tick(4);
                g.tick(8); g.b = 0x18;
                g.tick(4);
                g.tick(4); g.op_daa();
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7D07; return;
            }
            0x7D07 => {
                g.tick(8); g.h = 0x00;
                g.tick(4); g.do_stop(); g.pc = 0x7D0B; return;
            }
            0x7D0B => {
                g.tick(4); g.op_daa();
                g.tick(4);
                g.tick(12); g.write8(0x2618, (g.sp & 0xFF) as u8); g.write8(0x2619, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(12); g.write8(0x2720, (g.sp & 0xFF) as u8); g.write8(0x2721, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(4);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7D3E;
                    return;
                }
                g.tick(8);
                g.pc = 0x7D18;
                if g.should_yield() { return; }
                continue;
            }
            0x7D18 => {
                g.tick(4);
                g.tick(8); g.b = 0x00;
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.pc = 0x7D1D;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

