// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x01 (part 3).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_01_5ece(g: &mut Gb) {
    loop {
        match g.pc {
            0x5ECE => {
                g.tick(12); g.set_hl(0x5FB9);
                g.tick(16); g.push16(0x5ED4); g.pc = 0x3C36; return;
            }
            0x5ED4 => {
                g.tick(16); g.push16(0x5ED7); g.pc = 0x1E96; return;
            }
            0x5ED7 => {
                g.tick(16); g.push16(0x5EDA); g.pc = 0x16DD; return;
            }
            0x5EDA => {
                g.tick(8); g.a = 0x54;
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(16); g.push16(0x5EE5); g.pc = 0x132F; return;
            }
            0x5EE5 => {
                g.tick(12); g.set_hl(0xC3F6);
                g.tick(16); g.push16(0x5EEB); g.pc = 0x1144; return;
            }
            0x5EEB => {
                g.tick(16); g.push16(0x5EEE); g.pc = 0x5FF1; return;
            }
            0x5EEE => {
                g.tick(12); g.set_hl(0x5FBE);
                g.tick(16); g.push16(0x5EF4); g.pc = 0x3C36; return;
            }
            0x5EF4 => {
                g.tick(16); g.push16(0x5EF7); g.pc = 0x1E96; return;
            }
            0x5EF7 => {
                g.tick(16); g.push16(0x5EFA); g.pc = 0x16DD; return;
            }
            0x5EFA => {
                g.tick(12); g.set_de(0x5A97);
                g.tick(12); g.set_bc(0x0400);
                g.tick(16); g.push16(0x5F03); g.pc = 0x6010; return;
            }
            0x5F03 => {
                g.tick(16); g.push16(0x5F06); g.pc = 0x5FF1; return;
            }
            0x5F06 => {
                g.tick(12); g.set_hl(0x5FC8);
                g.tick(16); g.push16(0x5F0C); g.pc = 0x3C36; return;
            }
            0x5F0C => {
                g.tick(16); g.push16(0x5F0F); g.pc = 0x66DB; return;
            }
            0x5F0F => {
                g.tick(16); g.push16(0x5F12); g.pc = 0x1E96; return;
            }
            0x5F12 => {
                g.tick(16); g.push16(0x5F15); g.pc = 0x16DD; return;
            }
            0x5F15 => {
                g.tick(12); g.set_de(0x6049);
                g.tick(12); g.set_bc(0x1300);
                g.tick(16); g.push16(0x5F1E); g.pc = 0x6010; return;
            }
            0x5F1E => {
                g.tick(16); g.push16(0x5F21); g.pc = 0x5FD7; return;
            }
            0x5F21 => {
                g.tick(12); g.set_hl(0x5FCD);
                g.tick(16); g.push16(0x5F27); g.pc = 0x3C36; return;
            }
            0x5F27 => {
                g.tick(16); g.push16(0x5F2A); g.pc = 0x6722; return;
            }
            0x5F2A => {
                g.tick(16); g.push16(0x5F2D); g.pc = 0x1E96; return;
            }
            0x5F2D => {
                g.tick(16); g.push16(0x5F30); g.pc = 0x16DD; return;
            }
            0x5F30 => {
                g.tick(12); g.set_de(0x5A97);
                g.tick(12); g.set_bc(0x0400);
                g.tick(16); g.push16(0x5F39); g.pc = 0x6010; return;
            }
            0x5F39 => {
                g.tick(16); g.push16(0x5F3C); g.pc = 0x1EBD; return;
            }
            0x5F3C => {
                g.tick(12); g.a = g.read8(0xD72C);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5F48;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F42;
                if g.should_yield() { return; }
                continue;
            }
            0x5F42 => {
                g.tick(12); g.set_hl(0x5FD2);
                g.tick(16); g.push16(0x5F48); g.pc = 0x3C36; return;
            }
            0x5F48 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x9C;
                g.tick(16); g.push16(0x5F50); g.pc = 0x2238; return;
            }
            0x5F50 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x5F54); g.pc = 0x3E7E; return;
            }
            0x5F54 => {
                g.tick(8); g.c = 0x04;
                g.tick(16); g.push16(0x5F59); g.pc = 0x372F; return;
            }
            0x5F59 => {
                g.tick(12); g.set_hl(0x8000);
                g.tick(12); g.set_de(0x4571);
                g.tick(8); g.b = 0x05;
                g.tick(8); g.c = 0x0C;
                g.tick(16); g.push16(0x5F66); g.pc = 0x15FE; return;
            }
            0x5F66 => {
                g.tick(12); g.set_de(0x5B96);
                g.tick(12); g.set_bc(0x0400);
                g.tick(16); g.push16(0x5F6F); g.pc = 0x6010; return;
            }
            0x5F6F => {
                g.tick(8); g.c = 0x04;
                g.tick(16); g.push16(0x5F74); g.pc = 0x372F; return;
            }
            0x5F74 => {
                g.tick(12); g.set_de(0x5BF0);
                g.tick(12); g.set_bc(0x0400);
                g.tick(16); g.push16(0x5F7D); g.pc = 0x6010; return;
            }
            0x5F7D => {
                g.tick(16); g.push16(0x5F80); g.pc = 0x279C; return;
            }
            0x5F80 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xC0EF, g.a);
                g.tick(12); g.write8(0xC0F0, g.a);
                g.tick(8); g.a = 0x0A;
                g.tick(12); g.write8(0xCFC6, g.a);
                g.tick(16); g.push16(0x5F93); g.pc = 0x2233; return;
            }
            0x5F93 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x5F97); g.pc = 0x3E7E; return;
            }
            0x5F97 => {
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x5F9C); g.pc = 0x372F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_5f9c(g: &mut Gb) {
    loop {
        match g.pc {
            0x5F9C => {
                g.tick(12); g.set_hl(0xC40A);
                g.tick(12); g.set_bc(0x0707);
                g.tick(16); g.push16(0x5FA5); g.pc = 0x1692; return;
            }
            0x5FA5 => {
                g.tick(16); g.push16(0x5FA8); g.pc = 0x36A3; return;
            }
            0x5FA8 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x5FB2); g.pc = 0x372F; return;
            }
            0x5FB2 => {
                g.tick(16); g.push16(0x5FB5); g.pc = 0x1E96; return;
            }
            0x5FB5 => {
                g.tick(16); g.push16(0x5FB8); g.pc = 0x16DD; return;
            }
            0x5FB8 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5FD7 => {
                g.tick(12); g.set_hl(0x5FEB);
                g.tick(8); g.b = 0x06;
                g.pc = 0x5FDC;
                if g.should_yield() { return; }
            }
            0x5FDC => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x5FE2); g.pc = 0x3021; return;
            }
            0x5FE2 => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x5FE7); g.pc = 0x372F; return;
            }
            0x5FE7 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FDC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FEA;
                if g.should_yield() { return; }
                continue;
            }
            0x5FEA => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5FF1 => {
                g.tick(8); g.a = 0x77;
                g.tick(8); g.write8(0xFF4B, g.a);
                g.tick(16); g.push16(0x5FF8); g.pc = 0x1E64; return;
            }
            0x5FF8 => {
                g.tick(8); g.a = 0xE4;
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x5FFF); g.pc = 0x3021; return;
            }
            0x5FFF => {
                g.tick(16); g.push16(0x6002); g.pc = 0x1E64; return;
            }
            0x6002 => {
                g.tick(8); g.a = g.read8(0xFF4B);
                g.tick(8); g.alu_sub(0x08);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6009;
                if g.should_yield() { return; }
                continue;
            }
            0x6009 => {
                g.tick(8); g.write8(0xFF4B, g.a);
                g.tick(12);
                g.pc = 0x5FFF;
                if g.should_yield() { return; }
                continue;
            }
            0x600A => {
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(12);
                g.pc = 0x5FFF;
                if g.should_yield() { return; }
                continue;
            }
            0x600D => {
                g.tick(16); g.push16(0x6010); g.pc = 0x3ED7; return;
            }
            0x6010 => {
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x6015); g.pc = 0x36E3; return;
            }
            0x6015 => {
                g.tick(8); g.a = 0x00;
                g.tick(16); g.push16(0x601A); g.pc = 0x3E99; return;
            }
            0x601A => {
                g.tick(12); g.set_hl(0xA188);
                g.tick(12); g.set_de(0xA000);
                g.tick(12); g.set_bc(0x0310);
                g.tick(16); g.push16(0x6026); g.pc = 0x00B1; return;
            }
            0x6026 => {
                g.tick(16); g.push16(0x6029); g.pc = 0x3EA9; return;
            }
            0x6029 => {
                g.tick(12); g.set_de(0x9000);
                g.tick(16); g.push16(0x602F); g.pc = 0x14C7; return;
            }
            0x602F => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0xC3C3);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x603A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6037;
                if g.should_yield() { return; }
                continue;
            }
            0x6037 => {
                g.tick(12); g.set_hl(0xC3F6);
                g.pc = 0x603A;
                if g.should_yield() { return; }
            }
            0x603A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFE1, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x6042 => {
                g.tick(16); g.push16(0x6045); g.pc = 0x6073; return;
            }
            0x6045 => {
                g.tick(8); g.a = 0x19;
                g.tick(16); g.push16(0x604A); g.pc = 0x3EB4; return;
            }
            0x604A => {
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(2, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFB; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6058;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6053;
                if g.should_yield() { return; }
                continue;
            }
            0x6053 => {
                g.tick(12); g.a = g.read8(0xD719);
                g.tick(12);
                g.pc = 0x6061;
                if g.should_yield() { return; }
                continue;
            }
            0x6058 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x605F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x605C;
                if g.should_yield() { return; }
                continue;
            }
            0x605C => {
                g.tick(16); g.push16(0x605F); g.pc = 0x625C; return;
            }
            0x605F => {
                g.tick(8); g.a = 0x00;
                g.pc = 0x6061;
                if g.should_yield() { return; }
            }
            0x6061 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD72C);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6069;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6068;
                if g.should_yield() { return; }
                continue;
            }
            0x6068 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.pc = 0x6069;
                if g.should_yield() { return; }
            }
            0x6069 => {
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x606F;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_606f(g: &mut Gb) {
    loop {
        match g.pc {
            0x606F => {
                g.tick(12); g.write8(0xD364, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6073 => {
                g.tick(12); g.a = g.read8(0xD72C);
                g.tick(8); g.alu_cp(0xEF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6088;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x607A;
                if g.should_yield() { return; }
                continue;
            }
            0x607A => {
                g.tick(12); g.set_hl(0x619C);
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60A8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6083;
                if g.should_yield() { return; }
                continue;
            }
            0x6083 => {
                g.tick(12); g.set_hl(0x61A4);
                g.tick(12);
                g.pc = 0x60A8;
                if g.should_yield() { return; }
                continue;
            }
            0x6088 => {
                g.tick(8); g.alu_cp(0xF0);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x609A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x608C;
                if g.should_yield() { return; }
                continue;
            }
            0x608C => {
                g.tick(12); g.set_hl(0x61AC);
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60A8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6095;
                if g.should_yield() { return; }
                continue;
            }
            0x6095 => {
                g.tick(12); g.set_hl(0x61B4);
                g.tick(12);
                g.pc = 0x60A8;
                if g.should_yield() { return; }
                continue;
            }
            0x609A => {
                g.tick(12); g.a = g.read8(0xD731);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60BA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60A1;
                if g.should_yield() { return; }
                continue;
            }
            0x60A1 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60BA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60A5;
                if g.should_yield() { return; }
                continue;
            }
            0x60A5 => {
                g.tick(12); g.set_hl(0x6194);
                g.pc = 0x60A8;
                if g.should_yield() { return; }
            }
            0x60A8 => {
                g.tick(12); g.set_de(0xD35D);
                g.tick(8); g.c = 0x07;
                g.pc = 0x60AD;
                if g.should_yield() { return; }
            }
            0x60AD => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60AD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60B3;
                if g.should_yield() { return; }
                continue;
            }
            0x60B3 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD366, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12);
                g.pc = 0x6127;
                if g.should_yield() { return; }
                continue;
            }
            0x60BA => {
                g.tick(12); g.a = g.read8(0xD364);
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60CF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60C4;
                if g.should_yield() { return; }
                continue;
            }
            0x60C4 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6102;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60CA;
                if g.should_yield() { return; }
                continue;
            }
            0x60CA => {
                g.tick(12); g.a = g.read8(0xD718);
                g.tick(12);
                g.pc = 0x6105;
                if g.should_yield() { return; }
                continue;
            }
            0x60CF => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xEF; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD71C);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.write8(0xD35D, g.a);
                g.tick(12); g.a = g.read8(0xD71D);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0x6133);
                g.tick(12); g.set_de(0x0000);
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xD12E, g.a);
                g.pc = 0x60EA;
                if g.should_yield() { return; }
            }
            0x60EA => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60F1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60EE;
                if g.should_yield() { return; }
                continue;
            }
            0x60EE => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x60F5;
                if g.should_yield() { return; }
                continue;
            }
            0x60F1 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60FC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60F5;
                if g.should_yield() { return; }
                continue;
            }
            0x60F5 => {
                g.tick(12); g.a = g.read8(0xD12E);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12);
                g.pc = 0x60EA;
                if g.should_yield() { return; }
                continue;
            }
            0x60FC => {
                g.tick(12); g.set_hl(0x614C);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12);
                g.pc = 0x6118;
                if g.should_yield() { return; }
                continue;
            }
            0x6102 => {
                g.tick(12); g.a = g.read8(0xD719);
                g.pc = 0x6105;
                if g.should_yield() { return; }
            }
            0x6105 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.write8(0xD35D, g.a);
                g.tick(12); g.set_hl(0x61BC);
                g.pc = 0x610C;
                if g.should_yield() { return; }
            }
            0x610C => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6115;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6111;
                if g.should_yield() { return; }
                continue;
            }
            0x6111 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x610C;
                if g.should_yield() { return; }
                continue;
            }
            0x6115 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.pc = 0x6118;
                if g.should_yield() { return; }
            }
            0x6118 => {
                g.tick(12); g.set_de(0xD35E);
                g.tick(8); g.c = 0x06;
                g.pc = 0x611D;
                if g.should_yield() { return; }
            }
            0x611D => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x611D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6123;
                if g.should_yield() { return; }
                continue;
            }
            0x6123 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD366, g.a);
                g.pc = 0x6127;
                if g.should_yield() { return; }
            }
            0x6127 => {
                g.tick(12); g.write8(0xD4E1, g.a);
                g.tick(12); g.write8(0xD4E2, g.a);
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xD42E, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x615A => {
                g.tick(4); g.op_rlca();
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.set_bc(0x4801);
                g.tick(8); g.push16(0x6160); g.pc = 0x0000; return;
            }
            0x6160 => {
                g.tick(4); g.op_rlca();
                g.tick(8); g.d = 0x01;
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.push16(0x6166); g.pc = 0x0000; return;
            }
            0x6166 => {
                g.tick(4); g.op_rlca();
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.set_bc(0x4600);
                g.tick(8); g.push16(0x616C); g.pc = 0x0000; return;
            }
            0x616C => {
                g.tick(4); g.op_rlca();
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.set_bc(0x9301);
                g.tick(8); g.push16(0x6172); g.pc = 0x0000; return;
            }
            0x6172 => {
                g.tick(8); g.c = 0x04;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(8); g.push16(0x6178); g.pc = 0x0000; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_6178(g: &mut Gb) {
    loop {
        match g.pc {
            0x6178 => {
                g.tick(8); g.c = 0x05;
                g.tick(4);
                g.tick(12); g.set_bc(0xC7B1);
                g.tick(4); g.do_stop(); g.pc = 0x6180; return;
            }
            0x6180 => {
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(8); g.push16(0x6184); g.pc = 0x0000; return;
            }
            0x6184 => {
                g.tick(8); g.c = 0x10;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(8); g.push16(0x618A); g.pc = 0x0000; return;
            }
            0x618A => {
                g.tick(8); g.c = 0x10;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_sbc(v_t);
                g.tick(8); g.push16(0x6190); g.pc = 0x0000; return;
            }
            0x6190 => {
                g.tick(8); g.c = 0x12;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.h = 0x12;
                g.tick(8); g.push16(0x6197); g.pc = 0x0000; return;
            }
            0x6195 => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.push16(0x6197); g.pc = 0x0000; return;
            }
            0x6197 => {
                g.tick(8); g.b = 0x03;
                g.tick(4);
                g.tick(12); g.set_bc(0xEF04);
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(8); g.push16(0x619F); g.pc = 0x0000; return;
            }
            0x619F => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4);
                g.tick(12); g.set_bc(0xEF15);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(8); g.push16(0x61A7); g.pc = 0x0000; return;
            }
            0x61A7 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.pc = 0x61A8;
                if g.should_yield() { return; }
            }
            0x61A8 => {
                g.tick(8); g.b = 0x00;
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(8); g.a = g.read8(0xFF0B);
                g.tick(8); g.push16(0x61AF); g.pc = 0x0000; return;
            }
            0x61AF => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4);
                g.tick(12); g.set_bc(0xF015);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(8); g.push16(0x61B7); g.pc = 0x0000; return;
            }
            0x61B7 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.b = 0x00;
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.a = g.read8(0xFF61);
                g.tick(12); g.set_bc(0xF600);
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4);
                g.pc = 0x61C6;
                return;
            }
            0x625C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x625D => {
                g.tick(16); g.push16(0x6260); g.pc = 0x370F; return;
            }
            0x6260 => {
                g.tick(16); g.push16(0x6263); g.pc = 0x3ED7; return;
            }
            0x6263 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x040B);
                if g.flag_z() {
                    g.tick(16); g.push16(0x6271); g.pc = 0x1692; return;
                }
                g.tick(12);
                g.pc = 0x6271;
                if g.should_yield() { return; }
                continue;
            }
            0x6271 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x627A); g.pc = 0x2E93; return;
            }
            0x627A => {
                g.tick(12); g.set_hl(0x62C8);
                g.tick(16); g.push16(0x6280); g.pc = 0x3C36; return;
            }
            0x6280 => {
                g.tick(12); g.set_hl(0xC43A);
                g.tick(12); g.set_bc(0x080F);
                g.tick(8); g.a = 0x14;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x628E); g.pc = 0x3010; return;
            }
            0x628E => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x62BD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6295;
                if g.should_yield() { return; }
                continue;
            }
            0x6295 => {
                g.tick(12); g.a = g.read8(0xCFCA);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(16); g.push16(0x62A6); g.pc = 0x6307; return;
            }
            0x62A6 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x62AF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x62AC;
                if g.should_yield() { return; }
                continue;
            }
            0x62AC => {
                g.tick(16); g.push16(0x62AF); g.pc = 0x3E1E; return;
            }
            0x62AF => {
                g.tick(16); g.push16(0x62B2); g.pc = 0x371B; return;
            }
            0x62B2 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(12); g.a = g.read8(0xCF4A);
                g.tick(8); g.alu_cp(0x50);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x62BD;
                if g.should_yield() { return; }
                continue;
            }
            0x62BD => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_hl(0xCD6D);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x62CD => {
                g.tick(12); g.set_hl(0xCEE9);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(16); g.push16(0x62DC); g.pc = 0x6307; return;
            }
            0x62DC => {
                g.tick(16); g.push16(0x62DF); g.pc = 0x3DD8; return;
            }
            0x62DF => {
                g.tick(16); g.push16(0x62E2); g.pc = 0x3DC2; return;
            }
            0x62E2 => {
                g.tick(16); g.push16(0x62E5); g.pc = 0x1E6F; return;
            }
            0x62E5 => {
                g.tick(12); g.a = g.read8(0xCF4A);
                g.tick(8); g.alu_cp(0x50);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6305;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x62EC;
                if g.should_yield() { return; }
                continue;
            }
            0x62EC => {
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(12); g.set_bc(0x000B);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x62F8); g.pc = 0x3A74; return;
            }
            0x62F8 => {
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(12); g.set_hl(0xCEE9);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x6303); g.pc = 0x00B1; return;
            }
            0x6303 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6305 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6307 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x6310); g.pc = 0x3DD8; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_6310(g: &mut Gb) {
    loop {
        match g.pc {
            0x6310 => {
                g.tick(16); g.push16(0x6313); g.pc = 0x16DD; return;
            }
            0x6313 => {
                g.tick(16); g.push16(0x6316); g.pc = 0x231C; return;
            }
            0x6316 => {
                g.tick(8); g.b = 0x08;
                g.tick(16); g.push16(0x631B); g.pc = 0x3E05; return;
            }
            0x631B => {
                g.tick(16); g.push16(0x631E); g.pc = 0x36C3; return;
            }
            0x631E => {
                g.tick(16); g.push16(0x6321); g.pc = 0x64CB; return;
            }
            0x6321 => {
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x57F9);
                g.tick(16); g.push16(0x6329); g.pc = 0x3E84; return;
            }
            0x6329 => {
                g.tick(12); g.set_hl(0xC3F0);
                g.tick(12); g.set_bc(0x0912);
                g.tick(16); g.push16(0x6332); g.pc = 0x16F0; return;
            }
            0x6332 => {
                g.tick(16); g.push16(0x6335); g.pc = 0x6676; return;
            }
            0x6335 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCC24, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC25, g.a);
                g.tick(12); g.write8(0xCC2A, g.a);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCC29, g.a);
                g.tick(8); g.a = 0x07;
                g.tick(12); g.write8(0xCC28, g.a);
                g.tick(8); g.a = 0x50;
                g.tick(12); g.write8(0xCF4A, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xCEEA);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD08A, g.a);
                g.pc = 0x635D;
                if g.should_yield() { return; }
            }
            0x635D => {
                g.tick(16); g.push16(0x6360); g.pc = 0x64ED; return;
            }
            0x6360 => {
                g.tick(16); g.push16(0x6363); g.pc = 0x3DE0; return;
            }
            0x6363 => {
                g.tick(12); g.a = g.read8(0xCEEA);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x639D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6369;
                if g.should_yield() { return; }
                continue;
            }
            0x6369 => {
                g.tick(16); g.push16(0x636C); g.pc = 0x658C; return;
            }
            0x636C => {
                g.tick(16); g.push16(0x636F); g.pc = 0x3B6D; return;
            }
            0x636F => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x5784);
                g.tick(16); g.push16(0x637B); g.pc = 0x3E84; return;
            }
            0x637B => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(16); g.push16(0x6382); g.pc = 0x381E; return;
            }
            0x6382 => {
                g.tick(8); g.a = g.read8(0xFFB3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x636F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6387;
                if g.should_yield() { return; }
                continue;
            }
            0x6387 => {
                g.tick(12); g.set_hl(0x63CE);
                g.pc = 0x638A;
                if g.should_yield() { return; }
            }
            0x638A => {
                g.tick(8);
                let v_r = g.cb_sla(g.a); g.a = v_r;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6394;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x638E;
                if g.should_yield() { return; }
                continue;
            }
            0x638E => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x638A;
                if g.should_yield() { return; }
                continue;
            }
            0x6394 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.push16(g.de());
                g.tick(4); g.pc = g.hl(); return;
            }
            0x639D => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.set_hl(0xCF4A);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x63A7); g.pc = 0x00B1; return;
            }
            0x63A7 => {
                g.tick(16); g.push16(0x63AA); g.pc = 0x3DD8; return;
            }
            0x63AA => {
                g.tick(16); g.push16(0x63AD); g.pc = 0x16DD; return;
            }
            0x63AD => {
                g.tick(16); g.push16(0x63B0); g.pc = 0x0082; return;
            }
            0x63B0 => {
                g.tick(16); g.push16(0x63B3); g.pc = 0x3E03; return;
            }
            0x63B3 => {
                g.tick(16); g.push16(0x63B6); g.pc = 0x3DE0; return;
            }
            0x63B6 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD08A, g.a);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x36A3;
                    return;
                }
                g.tick(12);
                g.pc = 0x63C6;
                if g.should_yield() { return; }
                continue;
            }
            0x63C6 => {
                g.tick(12); g.set_hl(0x6FE7);
                g.tick(8); g.b = 0x0F;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x63EE => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.set_de(0x635D);
                g.tick(8); g.push16(g.de());
                g.pc = 0x63F3;
                if g.should_yield() { return; }
            }
            0x63F3 => {
                g.tick(12); g.a = g.read8(0xCEEB);
                g.tick(8); g.alu_xor(0x01);
                g.tick(12); g.write8(0xCEEB, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x63FC => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCEEA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6402 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.alu_cp(0x05);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6410;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6409;
                if g.should_yield() { return; }
                continue;
            }
            0x6409 => {
                g.tick(12); g.a = g.read8(0xCC25);
                g.tick(8); g.alu_cp(0x11);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x63FC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6410;
                if g.should_yield() { return; }
                continue;
            }
            0x6410 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.alu_cp(0x06);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x641E;
                    return;
                }
                g.tick(8);
                g.pc = 0x6417;
                if g.should_yield() { return; }
                continue;
            }
            0x6417 => {
                g.tick(12); g.a = g.read8(0xCC25);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x63EE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x641E;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_641e(g: &mut Gb) {
    loop {
        match g.pc {
            0x641E => {
                g.tick(12); g.set_hl(0xCC30);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEED, g.a);
                g.tick(16); g.push16(0x642C); g.pc = 0x6669; return;
            }
            0x642C => {
                g.tick(12); g.a = g.read8(0xCEED);
                g.tick(8); g.alu_cp(0xE5);
                g.tick(12); g.set_de(0x6603);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6453;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6436;
                if g.should_yield() { return; }
                continue;
            }
            0x6436 => {
                g.tick(8); g.alu_cp(0xE4);
                g.tick(12); g.set_de(0x6654);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6453;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x643D;
                if g.should_yield() { return; }
                continue;
            }
            0x643D => {
                g.tick(12); g.a = g.read8(0xD07C);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x644B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6444;
                if g.should_yield() { return; }
                continue;
            }
            0x6444 => {
                g.tick(12); g.a = g.read8(0xCEE9);
                g.tick(8); g.alu_cp(0x07);
                g.tick(12);
                g.pc = 0x6450;
                if g.should_yield() { return; }
                continue;
            }
            0x644B => {
                g.tick(12); g.a = g.read8(0xCEE9);
                g.tick(8); g.alu_cp(0x0A);
                g.pc = 0x6450;
                if g.should_yield() { return; }
            }
            0x6450 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x645A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6452;
                if g.should_yield() { return; }
                continue;
            }
            0x6452 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6453 => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x6457); g.pc = 0x65EF; return;
            }
            0x6457 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6459;
                if g.should_yield() { return; }
                continue;
            }
            0x6459 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.pc = 0x645A;
                if g.should_yield() { return; }
            }
            0x645A => {
                g.tick(12); g.a = g.read8(0xCEED);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x50);
                g.tick(8); g.a = 0x90;
                g.tick(16); g.push16(0x6465); g.pc = 0x2238; return;
            }
            0x6465 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6466 => {
                g.tick(12); g.a = g.read8(0xCEE9);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x646B;
                if g.should_yield() { return; }
                continue;
            }
            0x646B => {
                g.tick(16); g.push16(0x646E); g.pc = 0x6669; return;
            }
            0x646E => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.write8(g.hl(), 0x50);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6472 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.alu_cp(0x06);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6478;
                if g.should_yield() { return; }
                continue;
            }
            0x6478 => {
                g.tick(12); g.a = g.read8(0xCC25);
                g.tick(8); g.alu_cp(0x11);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6484;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6480;
                if g.should_yield() { return; }
                continue;
            }
            0x6480 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12);
                g.pc = 0x64C5;
                if g.should_yield() { return; }
                continue;
            }
            0x6484 => {
                g.tick(8); g.a = 0x01;
                g.tick(12);
                g.pc = 0x64C5;
                if g.should_yield() { return; }
                continue;
            }
            0x6488 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.alu_cp(0x06);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x648E;
                if g.should_yield() { return; }
                continue;
            }
            0x648E => {
                g.tick(12); g.a = g.read8(0xCC25);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6498;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6495;
                if g.should_yield() { return; }
                continue;
            }
            0x6495 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12);
                g.pc = 0x64C5;
                if g.should_yield() { return; }
                continue;
            }
            0x6498 => {
                g.tick(8); g.a = 0x11;
                g.tick(12);
                g.pc = 0x64C5;
                if g.should_yield() { return; }
                continue;
            }
            0x649C => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x64A5;
                if g.should_yield() { return; }
                continue;
            }
            0x64A5 => {
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12);
                g.pc = 0x64C5;
                if g.should_yield() { return; }
                continue;
            }
            0x64AE => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(8); g.alu_cp(0x07);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x64C0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x64B9;
                if g.should_yield() { return; }
                continue;
            }
            0x64B9 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12);
                g.pc = 0x64C5;
                if g.should_yield() { return; }
                continue;
            }
            0x64C0 => {
                g.tick(8); g.alu_cp(0x06);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x64C3;
                if g.should_yield() { return; }
                continue;
            }
            0x64C3 => {
                g.tick(8); g.a = 0x01;
                g.pc = 0x64C5;
                if g.should_yield() { return; }
            }
            0x64C5 => {
                g.tick(12); g.write8(0xCC25, g.a);
                g.tick(16);
                g.pc = 0x3BE6;
                return;
            }
            0x64CB => {
                g.tick(12); g.set_de(0x64E5);
                g.tick(12); g.set_hl(0x8F00);
                g.tick(8); g.c = 0x04;
                g.pc = 0x64D3;
                if g.should_yield() { return; }
            }
            0x64D3 => {
                g.tick(8); g.a = g.read8(0xFF41);
                g.tick(8); g.alu_and(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x64D3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x64D9;
                if g.should_yield() { return; }
                continue;
            }
            0x64D9 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x64D3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x64E4;
                if g.should_yield() { return; }
                continue;
            }
            0x64E4 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x64ED => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.a = g.read8(0xCEEB);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_de(0x651C);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x64FC;
                    return;
                }
                g.tick(8);
                g.pc = 0x64F9;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_64f9(g: &mut Gb) {
    loop {
        match g.pc {
            0x64F9 => {
                g.tick(12); g.set_de(0x6554);
                g.pc = 0x64FC;
                if g.should_yield() { return; }
            }
            0x64FC => {
                g.tick(12); g.set_hl(0xC406);
                g.tick(12); g.set_bc(0x0509);
                g.pc = 0x6502;
                if g.should_yield() { return; }
            }
            0x6502 => {
                g.tick(8); g.push16(g.bc());
                g.pc = 0x6503;
                if g.should_yield() { return; }
            }
            0x6503 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6503;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x650A;
                if g.should_yield() { return; }
                continue;
            }
            0x650A => {
                g.tick(12); g.set_bc(0x0016);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6502;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6512;
                if g.should_yield() { return; }
                continue;
            }
            0x6512 => {
                g.tick(16); g.push16(0x6515); g.pc = 0x1723; return;
            }
            0x6515 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16);
                g.pc = 0x3DDB;
                return;
            }
            0x658C => {
                g.tick(16); g.push16(0x658F); g.pc = 0x6669; return;
            }
            0x658F => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xCEE9, g.a);
                g.tick(12); g.set_hl(0xC3D2);
                g.tick(12); g.set_bc(0x010A);
                g.tick(16); g.push16(0x659C); g.pc = 0x1692; return;
            }
            0x659C => {
                g.tick(12); g.set_hl(0xC3D2);
                g.tick(12); g.set_de(0xCF4A);
                g.tick(16); g.push16(0x65A5); g.pc = 0x1723; return;
            }
            0x65A5 => {
                g.tick(12); g.set_hl(0xC3E6);
                g.tick(12); g.a = g.read8(0xD07C);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x65B3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65AF;
                if g.should_yield() { return; }
                continue;
            }
            0x65AF => {
                g.tick(8); g.b = 0x07;
                g.tick(12);
                g.pc = 0x65B5;
                if g.should_yield() { return; }
                continue;
            }
            0x65B3 => {
                g.tick(8); g.b = 0x0A;
                g.pc = 0x65B5;
                if g.should_yield() { return; }
            }
            0x65B5 => {
                g.tick(8); g.a = 0x76;
                g.pc = 0x65B7;
                if g.should_yield() { return; }
            }
            0x65B7 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65B7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65BB;
                if g.should_yield() { return; }
                continue;
            }
            0x65BB => {
                g.tick(12); g.a = g.read8(0xD07C);
                g.tick(8); g.alu_cp(0x02);
                g.tick(12); g.a = g.read8(0xCEE9);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x65C9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65C5;
                if g.should_yield() { return; }
                continue;
            }
            0x65C5 => {
                g.tick(8); g.alu_cp(0x07);
                g.tick(12);
                g.pc = 0x65CB;
                if g.should_yield() { return; }
                continue;
            }
            0x65C9 => {
                g.tick(8); g.alu_cp(0x0A);
                g.pc = 0x65CB;
                if g.should_yield() { return; }
            }
            0x65CB => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65E5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65CD;
                if g.should_yield() { return; }
                continue;
            }
            0x65CD => {
                g.tick(16); g.push16(0x65D0); g.pc = 0x3BE6; return;
            }
            0x65D0 => {
                g.tick(8); g.a = 0x11;
                g.tick(12); g.write8(0xCC25, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.a = g.read8(0xD07C);
                g.tick(8); g.alu_cp(0x02);
                g.tick(8); g.a = 0x09;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x65E5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65E3;
                if g.should_yield() { return; }
                continue;
            }
            0x65E3 => {
                g.tick(8); g.a = 0x06;
                g.pc = 0x65E5;
                if g.should_yield() { return; }
            }
            0x65E5 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC3E6);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x77);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x65EF => {
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x65F3); g.pc = 0x6669; return;
            }
            0x65F3 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0x0002);
                g.tick(16); g.push16(0x65FC); g.pc = 0x3DA7; return;
            }
            0x65FC => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x65FD;
                if g.should_yield() { return; }
                continue;
            }
            0x65FD => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEED, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6669 => {
                g.tick(12); g.set_hl(0xCF4A);
                g.tick(8); g.c = 0x00;
                g.pc = 0x666E;
                if g.should_yield() { return; }
            }
            0x666E => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x50);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6672;
                if g.should_yield() { return; }
                continue;
            }
            0x6672 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(12);
                g.pc = 0x666E;
                if g.should_yield() { return; }
                continue;
            }
            0x6676 => {
                g.tick(12); g.set_hl(0xC3B4);
                g.tick(12); g.a = g.read8(0xD07C);
                g.tick(12); g.set_de(0x66BD);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x66B2;
                    return;
                }
                g.tick(8);
                g.pc = 0x6682;
                if g.should_yield() { return; }
                continue;
            }
            0x6682 => {
                g.tick(12); g.set_de(0x66C3);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x66B2;
                    return;
                }
                g.tick(8);
                g.pc = 0x6688;
                if g.should_yield() { return; }
                continue;
            }
            0x6688 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xCD5D, g.a);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x592F);
                g.tick(16); g.push16(0x6697); g.pc = 0x3E84; return;
            }
            0x6697 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x669E); g.pc = 0x2E93; return;
            }
            0x669E => {
                g.tick(12); g.set_hl(0xC3B8);
                g.tick(16); g.push16(0x66A4); g.pc = 0x1723; return;
            }
            0x66A4 => {
                g.tick(12); g.set_hl(0x0001);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0xC9);
                g.tick(12); g.set_hl(0xC3DD);
                g.tick(12); g.set_de(0x66D1);
                g.tick(12);
                g.pc = 0x66BA;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_66b2(g: &mut Gb) {
    loop {
        match g.pc {
            0x66B2 => {
                g.tick(16); g.push16(0x66B5); g.pc = 0x1723; return;
            }
            0x66B5 => {
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(12); g.set_de(0x66CB);
                g.pc = 0x66BA;
                if g.should_yield() { return; }
            }
            0x66BA => {
                g.tick(16);
                g.pc = 0x1723;
                return;
            }
            0x66DB => {
                g.tick(16); g.push16(0x66DE); g.pc = 0x6790; return;
            }
            0x66DE => {
                g.tick(12); g.set_de(0x6827);
                g.tick(16); g.push16(0x66E4); g.pc = 0x67EC; return;
            }
            0x66E4 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x66F8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x66EA;
                if g.should_yield() { return; }
                continue;
            }
            0x66EA => {
                g.tick(12); g.set_hl(0x6874);
                g.tick(16); g.push16(0x66F0); g.pc = 0x6858; return;
            }
            0x66F0 => {
                g.tick(12); g.set_de(0xD157);
                g.tick(16); g.push16(0x66F6); g.pc = 0x676A; return;
            }
            0x66F6 => {
                g.tick(12);
                g.pc = 0x6717;
                if g.should_yield() { return; }
                continue;
            }
            0x66F8 => {
                g.tick(12); g.set_hl(0xD157);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(16); g.push16(0x6702); g.pc = 0x6307; return;
            }
            0x6702 => {
                g.tick(12); g.a = g.read8(0xCF4A);
                g.tick(8); g.alu_cp(0x50);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x66F8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6709;
                if g.should_yield() { return; }
                continue;
            }
            0x6709 => {
                g.tick(16); g.push16(0x670C); g.pc = 0x16DD; return;
            }
            0x670C => {
                g.tick(16); g.push16(0x670F); g.pc = 0x3DDB; return;
            }
            0x670F => {
                g.tick(12); g.set_de(0x5A97);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x6717); g.pc = 0x6010; return;
            }
            0x6717 => {
                g.tick(12); g.set_hl(0x671D);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x6722 => {
                g.tick(16); g.push16(0x6725); g.pc = 0x6790; return;
            }
            0x6725 => {
                g.tick(12); g.set_de(0x6840);
                g.tick(16); g.push16(0x672B); g.pc = 0x67EC; return;
            }
            0x672B => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x673F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6731;
                if g.should_yield() { return; }
                continue;
            }
            0x6731 => {
                g.tick(12); g.set_hl(0x688D);
                g.tick(16); g.push16(0x6737); g.pc = 0x6858; return;
            }
            0x6737 => {
                g.tick(12); g.set_de(0xD349);
                g.tick(16); g.push16(0x673D); g.pc = 0x676A; return;
            }
            0x673D => {
                g.tick(12);
                g.pc = 0x675F;
                if g.should_yield() { return; }
                continue;
            }
            0x673F => {
                g.tick(12); g.set_hl(0xD349);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(16); g.push16(0x674A); g.pc = 0x6307; return;
            }
            0x674A => {
                g.tick(12); g.a = g.read8(0xCF4A);
                g.tick(8); g.alu_cp(0x50);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x673F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6751;
                if g.should_yield() { return; }
                continue;
            }
            0x6751 => {
                g.tick(16); g.push16(0x6754); g.pc = 0x16DD; return;
            }
            0x6754 => {
                g.tick(16); g.push16(0x6757); g.pc = 0x3DDB; return;
            }
            0x6757 => {
                g.tick(12); g.set_de(0x6049);
                g.tick(8); g.b = 0x13;
                g.tick(16); g.push16(0x675F); g.pc = 0x6010; return;
            }
            0x675F => {
                g.tick(12); g.set_hl(0x6765);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x676A => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x0C0B);
                g.tick(16); g.push16(0x6774); g.pc = 0x1692; return;
            }
            0x6774 => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x6779); g.pc = 0x372F; return;
            }
            0x6779 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.set_hl(0xCD6D);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x6783); g.pc = 0x00B1; return;
            }
            0x6783 => {
                g.tick(16); g.push16(0x6786); g.pc = 0x3DDB; return;
            }
            0x6786 => {
                g.tick(12); g.set_hl(0xC3FC);
                g.tick(12); g.set_de(0x067D);
                g.tick(8); g.a = 0xFF;
                g.tick(12);
                g.pc = 0x6797;
                if g.should_yield() { return; }
                continue;
            }
            0x6790 => {
                g.tick(12); g.set_hl(0xC3F5);
                g.tick(12); g.set_de(0x067D);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x6797;
                if g.should_yield() { return; }
            }
            0x6797 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.a = g.read8(0xFF8D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x67AB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x67A8;
                if g.should_yield() { return; }
                continue;
            }
            0x67A8 => {
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.pc = 0x67AB;
                if g.should_yield() { return; }
            }
            0x67AB => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.pc = 0x67AD;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

