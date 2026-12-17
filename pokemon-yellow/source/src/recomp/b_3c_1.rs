// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x3C (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_3c_5b21(g: &mut Gb) {
    loop {
        match g.pc {
            0x5B21 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B27 => {
                g.tick(12); g.a = g.read8(0xD7EA);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B36;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B2E;
                if g.should_yield() { return; }
                continue;
            }
            0x5B2E => {
                g.tick(12); g.set_hl(0x5B42);
                g.tick(16); g.push16(0x5B34); g.pc = 0x3C36; return;
            }
            0x5B34 => {
                g.tick(12);
                g.pc = 0x5B3C;
                if g.should_yield() { return; }
                continue;
            }
            0x5B36 => {
                g.tick(12); g.set_hl(0x5B3D);
                g.tick(16); g.push16(0x5B3C); g.pc = 0x3C36; return;
            }
            0x5B3C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B47 => {
                g.tick(12); g.a = g.read8(0xD7EA);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B56;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B4E;
                if g.should_yield() { return; }
                continue;
            }
            0x5B4E => {
                g.tick(12); g.set_hl(0x5B62);
                g.tick(16); g.push16(0x5B54); g.pc = 0x3C36; return;
            }
            0x5B54 => {
                g.tick(12);
                g.pc = 0x5B5C;
                if g.should_yield() { return; }
                continue;
            }
            0x5B56 => {
                g.tick(12); g.set_hl(0x5B5D);
                g.tick(16); g.push16(0x5B5C); g.pc = 0x3C36; return;
            }
            0x5B5C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B67 => {
                g.tick(12); g.set_hl(0x5B6E);
                g.tick(16); g.push16(0x5B6D); g.pc = 0x3C36; return;
            }
            0x5B6D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B73 => {
                g.tick(12); g.a = g.read8(0xD72D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5B87;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5B7B;
                if g.should_yield() { return; }
                continue;
            }
            0x5B7B => {
                g.tick(12); g.set_hl(0x5B82);
                g.tick(16); g.push16(0x5B81); g.pc = 0x3C36; return;
            }
            0x5B81 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B87 => {
                g.tick(12); g.set_hl(0x5BBA);
                g.tick(16); g.push16(0x5B8D); g.pc = 0x3C36; return;
            }
            0x5B8D => {
                g.tick(16); g.push16(0x5B90); g.pc = 0x1E96; return;
            }
            0x5B90 => {
                g.tick(16); g.push16(0x5B93); g.pc = 0x2F66; return;
            }
            0x5B93 => {
                g.tick(8); g.a = 0x07;
                g.tick(16); g.push16(0x5B98); g.pc = 0x3EB4; return;
            }
            0x5B98 => {
                g.tick(8); g.a = 0xE8;
                g.tick(12); g.write8(0xC0EE, g.a);
                g.tick(16); g.push16(0x5BA0); g.pc = 0x2238; return;
            }
            0x5BA0 => {
                g.tick(12); g.a = g.read8(0xC026);
                g.tick(8); g.alu_cp(0xE8);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BA0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BA7;
                if g.should_yield() { return; }
                continue;
            }
            0x5BA7 => {
                g.tick(12); g.a = g.read8(0xD35A);
                g.tick(12); g.write8(0xC0EE, g.a);
                g.tick(16); g.push16(0x5BB0); g.pc = 0x2238; return;
            }
            0x5BB0 => {
                g.tick(16); g.push16(0x5BB3); g.pc = 0x1EBD; return;
            }
            0x5BB3 => {
                g.tick(12); g.set_hl(0x5BBF);
                g.tick(16); g.push16(0x5BB9); g.pc = 0x3C36; return;
            }
            0x5BB9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5BC4 => {
                g.tick(12); g.set_hl(0x5BDB);
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5BD2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5BCF;
                if g.should_yield() { return; }
                continue;
            }
            0x5BCF => {
                g.tick(12); g.set_hl(0x5BD6);
                g.pc = 0x5BD2;
                if g.should_yield() { return; }
            }
            0x5BD2 => {
                g.tick(16); g.push16(0x5BD5); g.pc = 0x3C36; return;
            }
            0x5BD5 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5BE0 => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BF0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BE7;
                if g.should_yield() { return; }
                continue;
            }
            0x5BE7 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x5BF9);
                g.tick(16); g.push16(0x5BEF); g.pc = 0x4A82; return;
            }
            0x5BEF => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5BF0 => {
                g.tick(8); g.b = 0x08;
                g.tick(12); g.set_hl(0x5BFE);
                g.tick(16); g.push16(0x5BF8); g.pc = 0x4A82; return;
            }
            0x5BF8 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5C03 => {
                g.tick(12); g.set_hl(0x5C0A);
                g.tick(16); g.push16(0x5C09); g.pc = 0x3C36; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3c_5c09(g: &mut Gb) {
    loop {
        match g.pc {
            0x5C09 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5C0F => {
                g.tick(12); g.set_hl(0x5C16);
                g.tick(16); g.push16(0x5C15); g.pc = 0x3C36; return;
            }
            0x5C15 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5C1B => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C2C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C22;
                if g.should_yield() { return; }
                continue;
            }
            0x5C22 => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x0D);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5CDE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5C2A;
                if g.should_yield() { return; }
                continue;
            }
            0x5C2A => {
                g.tick(12);
                g.pc = 0x5C48;
                if g.should_yield() { return; }
                continue;
            }
            0x5C2C => {
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C38;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C30;
                if g.should_yield() { return; }
                continue;
            }
            0x5C30 => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x0C);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5CDE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5C38;
                if g.should_yield() { return; }
                continue;
            }
            0x5C38 => {
                g.tick(12); g.a = g.read8(0xD753);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C4F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C3F;
                if g.should_yield() { return; }
                continue;
            }
            0x5C3F => {
                g.tick(12); g.set_hl(0x5D20);
                g.tick(16); g.push16(0x5C45); g.pc = 0x3C36; return;
            }
            0x5C45 => {
                g.tick(16);
                g.pc = 0x5CFC;
                return;
            }
            0x5C48 => {
                g.tick(12); g.a = g.read8(0xD753);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5C58;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C4F;
                if g.should_yield() { return; }
                continue;
            }
            0x5C4F => {
                g.tick(12); g.set_hl(0x5D25);
                g.tick(16); g.push16(0x5C55); g.pc = 0x3C36; return;
            }
            0x5C55 => {
                g.tick(16);
                g.pc = 0x5CFC;
                return;
            }
            0x5C58 => {
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x5C60); g.pc = 0x3010; return;
            }
            0x5C60 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(12); g.set_hl(0x5D02);
                g.tick(16); g.push16(0x5C69); g.pc = 0x3C36; return;
            }
            0x5C69 => {
                g.tick(16); g.push16(0x5C6C); g.pc = 0x35EF; return;
            }
            0x5C6C => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5CBF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C72;
                if g.should_yield() { return; }
                continue;
            }
            0x5C72 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF9F, g.a);
                g.tick(8); g.write8(0xFFA0, g.a);
                g.tick(8); g.a = 0x50;
                g.tick(8); g.write8(0xFFA1, g.a);
                g.tick(16); g.push16(0x5C7E); g.pc = 0x35C3; return;
            }
            0x5C7E => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5C89;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5C80;
                if g.should_yield() { return; }
                continue;
            }
            0x5C80 => {
                g.tick(12); g.set_hl(0x5D0C);
                g.tick(16); g.push16(0x5C86); g.pc = 0x3C36; return;
            }
            0x5C86 => {
                g.tick(16);
                g.pc = 0x5CBF;
                if g.should_yield() { return; }
                continue;
            }
            0x5C89 => {
                g.tick(12); g.set_hl(0x5D07);
                g.tick(16); g.push16(0x5C8F); g.pc = 0x3C36; return;
            }
            0x5C8F => {
                g.tick(12); g.set_hl(0xD753);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(12); g.write8(0xCD3E, g.a);
                g.tick(8); g.a = 0x50;
                g.tick(12); g.write8(0xCD3F, g.a);
                g.tick(12); g.set_hl(0xCD3F);
                g.tick(12); g.set_de(0xD348);
                g.tick(8); g.c = 0x03;
                g.tick(8); g.a = 0x0C;
                g.tick(16); g.push16(0x5CAD); g.pc = 0x3EB4; return;
            }
            0x5CAD => {
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x5CB5); g.pc = 0x3010; return;
            }
            0x5CB5 => {
                g.tick(8); g.a = 0xB2;
                g.tick(16); g.push16(0x5CBA); g.pc = 0x3736; return;
            }
            0x5CBA => {
                g.tick(16); g.push16(0x5CBD); g.pc = 0x373E; return;
            }
            0x5CBD => {
                g.tick(12);
                g.pc = 0x5CD7;
                if g.should_yield() { return; }
                continue;
            }
            0x5CBF => {
                g.tick(12); g.set_hl(0x5CFD);
                g.tick(16); g.push16(0x5CC5); g.pc = 0x3C36; return;
            }
            0x5CC5 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(8); g.a = 0x80;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(16); g.push16(0x5CD2); g.pc = 0x3415; return;
            }
            0x5CD2 => {
                g.tick(16); g.push16(0x5CD5); g.pc = 0x231C; return;
            }
            0x5CD5 => {
                g.tick(12);
                g.pc = 0x5CFC;
                return;
            }
            0x5CD7 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD618, g.a);
                g.tick(12);
                g.pc = 0x5CFC;
                return;
            }
            0x5CDE => {
                g.tick(12); g.set_hl(0x5D11);
                g.tick(16); g.push16(0x5CE4); g.pc = 0x3C36; return;
            }
            0x5CE4 => {
                g.tick(16); g.push16(0x5CE7); g.pc = 0x35EF; return;
            }
            0x5CE7 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.alu_cp(0x00);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5CF6;
                    return;
                }
                g.tick(8);
                g.pc = 0x5CEE;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3c_5cee(g: &mut Gb) {
    loop {
        match g.pc {
            0x5CEE => {
                g.tick(12); g.set_hl(0x5D16);
                g.tick(16); g.push16(0x5CF4); g.pc = 0x3C36; return;
            }
            0x5CF4 => {
                g.tick(12);
                g.pc = 0x5CFC;
                if g.should_yield() { return; }
                continue;
            }
            0x5CF6 => {
                g.tick(12); g.set_hl(0x5D1B);
                g.tick(16); g.push16(0x5CFC); g.pc = 0x3C36; return;
            }
            0x5CFC => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D2A => {
                g.tick(12); g.set_hl(0x5D31);
                g.tick(16); g.push16(0x5D30); g.pc = 0x3C36; return;
            }
            0x5D30 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D36 => {
                g.tick(12); g.a = g.read8(0xD753);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D64;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D3D;
                if g.should_yield() { return; }
                continue;
            }
            0x5D3D => {
                g.tick(12); g.set_hl(0x5D6B);
                g.tick(16); g.push16(0x5D43); g.pc = 0x3C36; return;
            }
            0x5D43 => {
                g.tick(12); g.set_bc(0x1F01);
                g.tick(16); g.push16(0x5D49); g.pc = 0x3E3F; return;
            }
            0x5D49 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5D5F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D4B;
                if g.should_yield() { return; }
                continue;
            }
            0x5D4B => {
                g.tick(12); g.set_hl(0xD753);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x33;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x5D5A); g.pc = 0x3EB4; return;
            }
            0x5D5A => {
                g.tick(12); g.set_hl(0x5D70);
                g.tick(12);
                g.pc = 0x5D67;
                if g.should_yield() { return; }
                continue;
            }
            0x5D5F => {
                g.tick(12); g.set_hl(0x5D7B);
                g.tick(12);
                g.pc = 0x5D67;
                if g.should_yield() { return; }
                continue;
            }
            0x5D64 => {
                g.tick(12); g.set_hl(0x5D76);
                g.pc = 0x5D67;
                if g.should_yield() { return; }
            }
            0x5D67 => {
                g.tick(16); g.push16(0x5D6A); g.pc = 0x3C36; return;
            }
            0x5D6A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D80 => {
                g.tick(12); g.set_hl(0x5D87);
                g.tick(16); g.push16(0x5D86); g.pc = 0x3C36; return;
            }
            0x5D86 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D8C => {
                g.tick(12); g.set_hl(0x5D93);
                g.tick(16); g.push16(0x5D92); g.pc = 0x3C36; return;
            }
            0x5D92 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D98 => {
                g.tick(12); g.set_hl(0x5D9F);
                g.tick(16); g.push16(0x5D9E); g.pc = 0x3C36; return;
            }
            0x5D9E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5DA4 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_hl(0x5E19);
                g.tick(16); g.push16(0x5DAF); g.pc = 0x3C36; return;
            }
            0x5DAF => {
                g.tick(16); g.push16(0x5DB2); g.pc = 0x2233; return;
            }
            0x5DB2 => {
                g.tick(8); g.c = 0x20;
                g.tick(16); g.push16(0x5DB7); g.pc = 0x372F; return;
            }
            0x5DB7 => {
                g.tick(12); g.set_hl(0x5E1E);
                g.tick(12); g.set_de(0xCD3F);
                g.tick(12); g.set_bc(0x0004);
                g.tick(16); g.push16(0x5DC3); g.pc = 0x00B1; return;
            }
            0x5DC3 => {
                g.tick(12); g.a = g.read8(0xC132);
                g.tick(12); g.set_hl(0xCD3F);
                g.pc = 0x5DC9;
                if g.should_yield() { return; }
            }
            0x5DC9 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5DC9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5DCD;
                if g.should_yield() { return; }
                continue;
            }
            0x5DCD => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.c = 0x1F;
                g.tick(8); g.a = 0xD0;
                g.tick(16); g.push16(0x5DD6); g.pc = 0x2211; return;
            }
            0x5DD6 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x5DD7;
                if g.should_yield() { return; }
            }
            0x5DD7 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xC132, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCD3F);
                g.tick(12); g.set_de(0xCD3E);
                g.tick(12); g.set_bc(0x0004);
                g.tick(16); g.push16(0x5DE8); g.pc = 0x00B1; return;
            }
            0x5DE8 => {
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(12); g.write8(0xCD42, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.c = 0x18;
                g.tick(16); g.push16(0x5DF4); g.pc = 0x372F; return;
            }
            0x5DF4 => {
                g.tick(12); g.a = g.read8(0xC026);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xC027);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5DD7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5DFE;
                if g.should_yield() { return; }
                continue;
            }
            0x5DFE => {
                g.tick(8); g.c = 0x30;
                g.tick(16); g.push16(0x5E03); g.pc = 0x372F; return;
            }
            0x5E03 => {
                g.tick(16); g.push16(0x5E06); g.pc = 0x216B; return;
            }
            0x5E06 => {
                g.tick(12); g.a = g.read8(0xD471);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5E0C;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3c_5e0c(g: &mut Gb) {
    loop {
        match g.pc {
            0x5E0C => {
                g.tick(12); g.set_hl(0x4E73);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x5E14); g.pc = 0x3E84; return;
            }
            0x5E14 => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5E15;
                if g.should_yield() { return; }
                continue;
            }
            0x5E15 => {
                g.tick(16); g.push16(0x5E18); g.pc = 0x153A; return;
            }
            0x5E18 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E22 => {
                g.tick(12); g.set_hl(0x5E2B);
                g.tick(8); g.b = 0x0C;
                g.tick(16); g.push16(0x5E2A); g.pc = 0x4A82; return;
            }
            0x5E2A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E30 => {
                g.tick(12); g.a = g.read8(0xD777);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E54;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E37;
                if g.should_yield() { return; }
                continue;
            }
            0x5E37 => {
                g.tick(12); g.set_hl(0x5E5B);
                g.tick(16); g.push16(0x5E3D); g.pc = 0x3C36; return;
            }
            0x5E3D => {
                g.tick(12); g.set_bc(0xDA01);
                g.tick(16); g.push16(0x5E43); g.pc = 0x3E3F; return;
            }
            0x5E43 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5E4F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5E45;
                if g.should_yield() { return; }
                continue;
            }
            0x5E45 => {
                g.tick(12); g.set_hl(0xD777);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5E60);
                g.tick(12);
                g.pc = 0x5E57;
                if g.should_yield() { return; }
                continue;
            }
            0x5E4F => {
                g.tick(12); g.set_hl(0x5E6B);
                g.tick(12);
                g.pc = 0x5E57;
                if g.should_yield() { return; }
                continue;
            }
            0x5E54 => {
                g.tick(12); g.set_hl(0x5E66);
                g.pc = 0x5E57;
                if g.should_yield() { return; }
            }
            0x5E57 => {
                g.tick(16); g.push16(0x5E5A); g.pc = 0x3C36; return;
            }
            0x5E5A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5E70 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_hl(0x5E96);
                g.tick(16); g.push16(0x5E7B); g.pc = 0x3C36; return;
            }
            0x5E7B => {
                g.tick(12); g.set_hl(0x4DB8);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x5E83); g.pc = 0x3E84; return;
            }
            0x5E83 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5E84;
                if g.should_yield() { return; }
                continue;
            }
            0x5E84 => {
                g.tick(12); g.set_hl(0x5E9C);
                g.tick(16); g.push16(0x5E8A); g.pc = 0x3C36; return;
            }
            0x5E8A => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(16); g.push16(0x5E92); g.pc = 0x5EA2; return;
            }
            0x5E92 => {
                g.tick(16); g.push16(0x5E95); g.pc = 0x3C36; return;
            }
            0x5E95 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EA2 => {
                g.tick(12); g.set_hl(0x5EB9);
                g.pc = 0x5EA5;
                if g.should_yield() { return; }
            }
            0x5EA5 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EB5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EAA;
                if g.should_yield() { return; }
                continue;
            }
            0x5EAA => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD46F);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5EB5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EB1;
                if g.should_yield() { return; }
                continue;
            }
            0x5EB1 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x5EA5;
                if g.should_yield() { return; }
                continue;
            }
            0x5EB5 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EF3 => {
                g.tick(12); g.set_hl(0x5EFA);
                g.tick(16); g.push16(0x5EF9); g.pc = 0x3C36; return;
            }
            0x5EF9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EFF => {
                g.tick(12); g.set_hl(0x5F06);
                g.tick(16); g.push16(0x5F05); g.pc = 0x3C36; return;
            }
            0x5F05 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F0B => {
                g.tick(12); g.set_hl(0x5F12);
                g.tick(16); g.push16(0x5F11); g.pc = 0x3C36; return;
            }
            0x5F11 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F17 => {
                g.tick(12); g.set_hl(0x5F1E);
                g.tick(16); g.push16(0x5F1D); g.pc = 0x3C36; return;
            }
            0x5F1D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F23 => {
                g.tick(12); g.set_hl(0x5F2C);
                g.tick(8); g.b = 0x00;
                g.tick(16); g.push16(0x5F2B); g.pc = 0x4A82; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3c_5f2b(g: &mut Gb) {
    loop {
        match g.pc {
            0x5F2B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F31 => {
                g.tick(12); g.a = g.read8(0xD782);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5F5B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F38;
                if g.should_yield() { return; }
                continue;
            }
            0x5F38 => {
                g.tick(12); g.set_hl(0x5F62);
                g.tick(16); g.push16(0x5F3E); g.pc = 0x3C36; return;
            }
            0x5F3E => {
                g.tick(12); g.set_bc(0x4501);
                g.tick(16); g.push16(0x5F44); g.pc = 0x3E3F; return;
            }
            0x5F44 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5F53;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F46;
                if g.should_yield() { return; }
                continue;
            }
            0x5F46 => {
                g.tick(12); g.set_hl(0xD782);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5F67);
                g.tick(16); g.push16(0x5F51); g.pc = 0x3C36; return;
            }
            0x5F51 => {
                g.tick(12);
                g.pc = 0x5F61;
                if g.should_yield() { return; }
                continue;
            }
            0x5F53 => {
                g.tick(12); g.set_hl(0x5F6D);
                g.tick(16); g.push16(0x5F59); g.pc = 0x3C36; return;
            }
            0x5F59 => {
                g.tick(12);
                g.pc = 0x5F61;
                if g.should_yield() { return; }
                continue;
            }
            0x5F5B => {
                g.tick(12); g.set_hl(0x5F72);
                g.tick(16); g.push16(0x5F61); g.pc = 0x3C36; return;
            }
            0x5F61 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F77 => {
                g.tick(12); g.set_hl(0x6025);
                g.tick(16); g.push16(0x5F7D); g.pc = 0x3C36; return;
            }
            0x5F7D => {
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x5F85); g.pc = 0x3010; return;
            }
            0x5F85 => {
                g.tick(16); g.push16(0x5F88); g.pc = 0x35EF; return;
            }
            0x5F88 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6012;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5F8F;
                if g.should_yield() { return; }
                continue;
            }
            0x5F8F => {
                g.tick(12); g.set_hl(0xD346);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5F9F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F98;
                if g.should_yield() { return; }
                continue;
            }
            0x5F98 => {
                g.tick(16); g.push16(0x5F9B); g.pc = 0x60CE; return;
            }
            0x5F9B => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6018;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F9D;
                if g.should_yield() { return; }
                continue;
            }
            0x5F9D => {
                g.tick(12);
                g.pc = 0x5FF2;
                if g.should_yield() { return; }
                continue;
            }
            0x5F9F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF9F, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(8); g.write8(0xFFA0, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(8); g.write8(0xFFA1, g.a);
                g.tick(16); g.push16(0x5FAD); g.pc = 0x35C3; return;
            }
            0x5FAD => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5FBC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FAF;
                if g.should_yield() { return; }
                continue;
            }
            0x5FAF => {
                g.tick(12); g.set_hl(0x6039);
                g.tick(16); g.push16(0x5FB5); g.pc = 0x3C36; return;
            }
            0x5FB5 => {
                g.tick(16); g.push16(0x5FB8); g.pc = 0x6077; return;
            }
            0x5FB8 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6018;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FBA;
                if g.should_yield() { return; }
                continue;
            }
            0x5FBA => {
                g.tick(12);
                g.pc = 0x5FF2;
                if g.should_yield() { return; }
                continue;
            }
            0x5FBC => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xCD3E, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xCD3F, g.a);
                g.tick(12); g.set_hl(0xCD3F);
                g.tick(12); g.set_de(0xD348);
                g.tick(8); g.c = 0x03;
                g.tick(8); g.a = 0x0C;
                g.tick(16); g.push16(0x5FD7); g.pc = 0x3EB4; return;
            }
            0x5FD7 => {
                g.tick(8); g.a = 0xB2;
                g.tick(16); g.push16(0x5FDC); g.pc = 0x3736; return;
            }
            0x5FDC => {
                g.tick(16); g.push16(0x5FDF); g.pc = 0x373E; return;
            }
            0x5FDF => {
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x5FE7); g.pc = 0x3010; return;
            }
            0x5FE7 => {
                g.tick(12); g.set_hl(0x602A);
                g.tick(16); g.push16(0x5FED); g.pc = 0x3C36; return;
            }
            0x5FED => {
                g.tick(8); g.a = 0x1E;
                g.tick(12); g.set_hl(0x01F6);
                g.pc = 0x5FF2;
                if g.should_yield() { return; }
            }
            0x5FF2 => {
                g.tick(12); g.write8(0xDA46, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD70C, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD70D, g.a);
                g.tick(8); g.a = 0x40;
                g.tick(8); g.c = 0x03;
                g.tick(16); g.push16(0x6004); g.pc = 0x6066; return;
            }
            0x6004 => {
                g.tick(12); g.set_hl(0xD78F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD61E, g.a);
                g.tick(12);
                g.pc = 0x6024;
                return;
            }
            0x6012 => {
                g.tick(12); g.set_hl(0x6034);
                g.tick(16); g.push16(0x6018); g.pc = 0x3C36; return;
            }
            0x6018 => {
                g.tick(8); g.a = 0x80;
                g.tick(8); g.c = 0x01;
                g.tick(16); g.push16(0x601F); g.pc = 0x6066; return;
            }
            0x601F => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD61E, g.a);
                g.pc = 0x6024;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3c_6024(g: &mut Gb) {
    loop {
        match g.pc {
            0x6024 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x603E => {
                g.tick(12); g.set_hl(0x6057);
                g.tick(16); g.push16(0x6044); g.pc = 0x3C36; return;
            }
            0x6044 => {
                g.tick(16); g.push16(0x6047); g.pc = 0x35EF; return;
            }
            0x6047 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0x6061);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6053;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6050;
                if g.should_yield() { return; }
                continue;
            }
            0x6050 => {
                g.tick(12); g.set_hl(0x605C);
                g.pc = 0x6053;
                if g.should_yield() { return; }
            }
            0x6053 => {
                g.tick(16); g.push16(0x6056); g.pc = 0x3C36; return;
            }
            0x6056 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6066 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x6074); g.pc = 0x166E; return;
            }
            0x6074 => {
                g.tick(16);
                g.pc = 0x3415;
                return;
            }
            0x6077 => {
                g.tick(12); g.set_hl(0xD346);
                g.tick(12); g.set_de(0xFF9F);
                g.tick(12); g.set_bc(0x0003);
                g.tick(16); g.push16(0x6083); g.pc = 0x00B1; return;
            }
            0x6083 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFA2, g.a);
                g.tick(8); g.write8(0xFFA3, g.a);
                g.tick(8); g.a = 0x17;
                g.tick(8); g.write8(0xFFA4, g.a);
                g.tick(8); g.a = 0x0D;
                g.tick(16); g.push16(0x6091); g.pc = 0x3EB4; return;
            }
            0x6091 => {
                g.tick(8); g.a = g.read8(0xFFA4);
                g.tick(16); g.push16(0x6096); g.pc = 0x611E; return;
            }
            0x6096 => {
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_hl(0xD346);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_bc(0x0003);
                g.tick(16); g.push16(0x60A1); g.pc = 0x166E; return;
            }
            0x60A1 => {
                g.tick(12); g.set_hl(0x60C4);
                g.tick(16); g.push16(0x60A7); g.pc = 0x3C46; return;
            }
            0x60A7 => {
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x60AF); g.pc = 0x3010; return;
            }
            0x60AF => {
                g.tick(12); g.set_hl(0x60C9);
                g.tick(16); g.push16(0x60B5); g.pc = 0x3C36; return;
            }
            0x60B5 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60BD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60B9;
                if g.should_yield() { return; }
                continue;
            }
            0x60B9 => {
                g.tick(8); g.alu_cp(0x1D);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x60BF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60BD;
                if g.should_yield() { return; }
                continue;
            }
            0x60BD => {
                g.tick(8); g.a = 0x1D;
                g.pc = 0x60BF;
                if g.should_yield() { return; }
            }
            0x60BF => {
                g.tick(12); g.set_hl(0x01F6);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x60CE => {
                g.tick(12); g.set_hl(0xD70C);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x6100);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(16); g.push16(0x60E2); g.pc = 0x3C36; return;
            }
            0x60E2 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60E9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60E7;
                if g.should_yield() { return; }
                continue;
            }
            0x60E7 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x60E9 => {
                g.tick(12); g.set_hl(0x60F6);
                g.tick(16); g.push16(0x60EF); g.pc = 0x3C46; return;
            }
            0x60EF => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.set_hl(0x01F6);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x611E => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.h = 0x00;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_and(0xF0);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(12); g.set_bc(0x000A);
                g.tick(16); g.push16(0x6130); g.pc = 0x3A74; return;
            }
            0x6130 => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6133 => {
                g.tick(12); g.a = g.read8(0xD799);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x613F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x613A;
                if g.should_yield() { return; }
                continue;
            }
            0x613A => {
                g.tick(12); g.set_hl(0x6146);
                g.tick(12);
                g.pc = 0x6142;
                if g.should_yield() { return; }
                continue;
            }
            0x613F => {
                g.tick(12); g.set_hl(0x614B);
                g.pc = 0x6142;
                if g.should_yield() { return; }
            }
            0x6142 => {
                g.tick(16); g.push16(0x6145); g.pc = 0x3C36; return;
            }
            0x6145 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6150 => {
                g.tick(12); g.set_hl(0x615D);
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x618C => {
                g.tick(12); g.a = g.read8(0xD7C5);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x61F3;
                    return;
                }
                g.tick(12);
                g.pc = 0x6193;
                if g.should_yield() { return; }
                continue;
            }
            0x6193 => {
                g.tick(12); g.set_hl(0x61FA);
                g.tick(16); g.push16(0x6199); g.pc = 0x3C36; return;
            }
            0x6199 => {
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x61A1); g.pc = 0x3010; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3c_61a1(g: &mut Gb) {
    loop {
        match g.pc {
            0x61A1 => {
                g.tick(16); g.push16(0x61A4); g.pc = 0x35EF; return;
            }
            0x61A4 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x61EE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x61AB;
                if g.should_yield() { return; }
                continue;
            }
            0x61AB => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF9F, g.a);
                g.tick(8); g.write8(0xFFA1, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(8); g.write8(0xFFA0, g.a);
                g.tick(16); g.push16(0x61B7); g.pc = 0x35C3; return;
            }
            0x61B7 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x61BE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x61B9;
                if g.should_yield() { return; }
                continue;
            }
            0x61B9 => {
                g.tick(12); g.set_hl(0x6204);
                g.tick(12);
                g.pc = 0x61F6;
                if g.should_yield() { return; }
                continue;
            }
            0x61BE => {
                g.tick(12); g.set_bc(0x8505);
                g.tick(16); g.push16(0x61C4); g.pc = 0x3E59; return;
            }
            0x61C4 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x61F9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x61C6;
                if g.should_yield() { return; }
                continue;
            }
            0x61C6 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(12); g.write8(0xCD3F, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xCD3E, g.a);
                g.tick(12); g.set_hl(0xCD3F);
                g.tick(12); g.set_de(0xD348);
                g.tick(8); g.c = 0x03;
                g.tick(8); g.a = 0x0C;
                g.tick(16); g.push16(0x61DF); g.pc = 0x3EB4; return;
            }
            0x61DF => {
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x61E7); g.pc = 0x3010; return;
            }
            0x61E7 => {
                g.tick(12); g.set_hl(0xD7C5);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x61F9;
                if g.should_yield() { return; }
                continue;
            }
            0x61EE => {
                g.tick(12); g.set_hl(0x61FF);
                g.tick(12);
                g.pc = 0x61F6;
                if g.should_yield() { return; }
                continue;
            }
            0x61F3 => {
                g.tick(12); g.set_hl(0x6209);
                g.pc = 0x61F6;
                if g.should_yield() { return; }
            }
            0x61F6 => {
                g.tick(16); g.push16(0x61F9); g.pc = 0x3C36; return;
            }
            0x61F9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6418 => {
                g.tick(12); g.set_hl(0x643B);
                g.tick(16); g.push16(0x641E); g.pc = 0x3C36; return;
            }
            0x641E => {
                g.tick(16); g.push16(0x6421); g.pc = 0x35EF; return;
            }
            0x6421 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6433;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6427;
                if g.should_yield() { return; }
                continue;
            }
            0x6427 => {
                g.tick(12); g.set_hl(0x6440);
                g.tick(16); g.push16(0x642D); g.pc = 0x3C36; return;
            }
            0x642D => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD660, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6433 => {
                g.tick(12); g.set_hl(0x6445);
                g.tick(16); g.push16(0x6439); g.pc = 0x3C36; return;
            }
            0x6439 => {
                g.tick(12);
                g.pc = 0x6427;
                if g.should_yield() { return; }
                continue;
            }
            0x644A => {
                g.tick(12); g.a = g.read8(0xD7F1);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x647E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6451;
                if g.should_yield() { return; }
                continue;
            }
            0x6451 => {
                g.tick(12); g.set_hl(0x648C);
                g.tick(16); g.push16(0x6457); g.pc = 0x3C36; return;
            }
            0x6457 => {
                g.tick(12); g.set_bc(0x3F01);
                g.tick(16); g.push16(0x645D); g.pc = 0x3E3F; return;
            }
            0x645D => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6485;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x645F;
                if g.should_yield() { return; }
                continue;
            }
            0x645F => {
                g.tick(12); g.set_hl(0x6491);
                g.tick(16); g.push16(0x6465); g.pc = 0x3C36; return;
            }
            0x6465 => {
                g.tick(12); g.set_hl(0xD7F1);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x10; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x6474); g.pc = 0x3EB4; return;
            }
            0x6474 => {
                g.tick(8); g.a = 0x0A;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x647E); g.pc = 0x3EB4; return;
            }
            0x647E => {
                g.tick(12); g.set_hl(0x649D);
                g.tick(16); g.push16(0x6484); g.pc = 0x3C36; return;
            }
            0x6484 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6485 => {
                g.tick(12); g.set_hl(0x6498);
                g.tick(16); g.push16(0x648B); g.pc = 0x3C36; return;
            }
            0x648B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x64A2 => {
                g.tick(12); g.set_hl(0x64A9);
                g.tick(16); g.push16(0x64A8); g.pc = 0x3C36; return;
            }
            0x64A8 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x64AE => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x58);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x64D2;
                    return;
                }
                g.tick(8);
                g.pc = 0x64B5;
                if g.should_yield() { return; }
                continue;
            }
            0x64B5 => {
                g.tick(16); g.push16(0x64B8); g.pc = 0x154A; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3c_64b8(g: &mut Gb) {
    loop {
        match g.pc {
            0x64B8 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x64D2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x64BA;
                if g.should_yield() { return; }
                continue;
            }
            0x64BA => {
                g.tick(12); g.a = g.read8(0xD660);
                g.tick(8); g.alu_cp(0x05);
                g.tick(8); g.e = 0x1B;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x64C2;
                if g.should_yield() { return; }
                continue;
            }
            0x64C2 => {
                g.tick(8); g.alu_cp(0x00);
                g.tick(8); g.e = 0x17;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x64C7;
                if g.should_yield() { return; }
                continue;
            }
            0x64C7 => {
                g.tick(12); g.set_hl(0xD7F1);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8); g.e = 0x20;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x64CF;
                if g.should_yield() { return; }
                continue;
            }
            0x64CF => {
                g.tick(8); g.e = 0x1F;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x64D2 => {
                g.tick(8); g.e = 0xFF;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x64D5 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(16); g.push16(0x64E1); g.pc = 0x231C; return;
            }
            0x64E1 => {
                g.tick(16); g.push16(0x64E4); g.pc = 0x231C; return;
            }
            0x64E4 => {
                g.tick(12); g.set_hl(0x6505);
                g.tick(16); g.push16(0x64EA); g.pc = 0x159B; return;
            }
            0x64EA => {
                g.tick(8); g.a = 0x0F;
                g.tick(12); g.write8(0xCD4F, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD50, g.a);
                g.tick(8); g.a = 0x4C;
                g.tick(16); g.push16(0x64F9); g.pc = 0x3EB4; return;
            }
            0x64F9 => {
                g.tick(16); g.push16(0x64FC); g.pc = 0x153A; return;
            }
            0x64FC => {
                g.tick(12); g.set_hl(0x4F20);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x6504); g.pc = 0x3E84; return;
            }
            0x6504 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x650B => {
                g.tick(12); g.set_hl(0x651C);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x6513); g.pc = 0x4A82; return;
            }
            0x6513 => {
                g.tick(12); g.set_hl(0x6521);
                g.tick(8); g.b = 0x0C;
                g.tick(16); g.push16(0x651B); g.pc = 0x4A82; return;
            }
            0x651B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x65F8 => {
                g.tick(12); g.set_hl(0xFFEB);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x668D);
                g.tick(12); g.set_de(0x0003);
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(16); g.push16(0x660C); g.pc = 0x3DA7; return;
            }
            0x660C => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6649;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x660E;
                if g.should_yield() { return; }
                continue;
            }
            0x660E => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x661B;
                if g.should_yield() { return; }
            }
            0x661B => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6649;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6620;
                if g.should_yield() { return; }
                continue;
            }
            0x6620 => {
                g.tick(12); g.write8(0xCD40, g.a);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCD41, g.a);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16); g.push16(0x662C); g.pc = 0x664E; return;
            }
            0x662C => {
                g.tick(8); g.a = g.read8(0xFFEA);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x663D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6631;
                if g.should_yield() { return; }
                continue;
            }
            0x6631 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCD3F);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x661B;
                if g.should_yield() { return; }
                continue;
            }
            0x663D => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCD3E, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6649 => {
                g.tick(8); g.a = 0xFF;
                g.tick(8); g.write8(0xFFEE, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x664E => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6663;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6655;
                if g.should_yield() { return; }
                continue;
            }
            0x6655 => {
                g.tick(8); g.alu_cp(0x08);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6672;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6659;
                if g.should_yield() { return; }
                continue;
            }
            0x6659 => {
                g.tick(8); g.alu_cp(0x0C);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6678;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x665D;
                if g.should_yield() { return; }
                continue;
            }
            0x665D => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12);
                g.pc = 0x6667;
                if g.should_yield() { return; }
                continue;
            }
            0x6663 => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.pc = 0x6667;
                if g.should_yield() { return; }
            }
            0x6667 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6688;
                    return;
                }
                g.tick(8);
                g.pc = 0x666A;
                if g.should_yield() { return; }
                continue;
            }
            0x666A => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6688;
                    return;
                }
                g.tick(8);
                g.pc = 0x6670;
                if g.should_yield() { return; }
                continue;
            }
            0x6670 => {
                g.tick(12);
                g.pc = 0x6685;
                return;
            }
            0x6672 => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12);
                g.pc = 0x667C;
                if g.should_yield() { return; }
                continue;
            }
            0x6678 => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x667C;
                if g.should_yield() { return; }
            }
            0x667C => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6688;
                    return;
                }
                g.tick(8);
                g.pc = 0x667F;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

