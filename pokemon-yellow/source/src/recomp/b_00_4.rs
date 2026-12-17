// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x00 (part 4).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_00_1db6(g: &mut Gb) {
    loop {
        match g.pc {
            0x1DB6 => {
                g.tick(16); g.push16(0x1DB9); g.pc = 0x1DC6; return;
            }
            0x1DB9 => {
                g.tick(16); g.push16(0x1DBC); g.pc = 0x3DE0; return;
            }
            0x1DBC => {
                g.tick(16); g.push16(0x1DBF); g.pc = 0x0082; return;
            }
            0x1DBF => {
                g.tick(8); g.a = 0xE3;
                g.tick(8); g.write8(0xFF40, g.a);
                g.tick(16);
                g.pc = 0x414B;
                return;
            }
            0x1DC6 => {
                g.tick(12); g.set_hl(0x8000);
                g.tick(12); g.set_bc(0x2000);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16);
                g.pc = 0x166E;
                return;
            }
            0x1DD0 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xC0EF, g.a);
                g.tick(12); g.write8(0xC0F0, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFC6, g.a);
                g.tick(12); g.write8(0xC0EE, g.a);
                g.tick(12); g.write8(0xCFC9, g.a);
                g.tick(16);
                g.pc = 0x2233;
                return;
            }
            0x1DE5 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = g.read8(0xFF4F);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF4F, g.a);
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(12); g.write8(0xD121, g.a);
                g.tick(8); g.a = g.read8(0xFFAE);
                g.tick(8); g.write8(0xFF43, g.a);
                g.tick(8); g.a = g.read8(0xFFAF);
                g.tick(8); g.write8(0xFF42, g.a);
                g.tick(12); g.a = g.read8(0xD09F);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1E06;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1E02;
                if g.should_yield() { return; }
                continue;
            }
            0x1E02 => {
                g.tick(8); g.a = g.read8(0xFFB0);
                g.tick(8); g.write8(0xFF4A, g.a);
                g.pc = 0x1E06;
                if g.should_yield() { return; }
            }
            0x1E06 => {
                g.tick(16); g.push16(0x1E09); g.pc = 0x1B30; return;
            }
            0x1E09 => {
                g.tick(16); g.push16(0x1E0C); g.pc = 0x1BB5; return;
            }
            0x1E0C => {
                g.tick(16); g.push16(0x1E0F); g.pc = 0x1ADA; return;
            }
            0x1E0F => {
                g.tick(16); g.push16(0x1E12); g.pc = 0x1C21; return;
            }
            0x1E12 => {
                g.tick(16); g.push16(0x1E15); g.pc = 0x1BD1; return;
            }
            0x1E15 => {
                g.tick(16); g.push16(0x1E18); g.pc = 0x1C75; return;
            }
            0x1E18 => {
                g.tick(16); g.push16(0x1E1B); g.pc = 0xFF80; return;
            }
            0x1E1B => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFB8, g.a);
                g.tick(12); g.write8(0x2000, g.a);
                g.tick(16); g.push16(0x1E25); g.pc = 0x499B; return;
            }
            0x1E25 => {
                g.tick(16); g.push16(0x1E28); g.pc = 0x1EF5; return;
            }
            0x1E28 => {
                g.tick(16); g.push16(0x1E2B); g.pc = 0x3E6D; return;
            }
            0x1E2B => {
                g.tick(16); g.push16(0x1E2E); g.pc = 0x01C8; return;
            }
            0x1E2E => {
                g.tick(8); g.a = g.read8(0xFFD6);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1E36;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1E33;
                if g.should_yield() { return; }
                continue;
            }
            0x1E33 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFD6, g.a);
                g.pc = 0x1E36;
                if g.should_yield() { return; }
            }
            0x1E36 => {
                g.tick(8); g.a = g.read8(0xFFD5);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1E3E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1E3B;
                if g.should_yield() { return; }
                continue;
            }
            0x1E3B => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFFD5, g.a);
                g.pc = 0x1E3E;
                if g.should_yield() { return; }
            }
            0x1E3E => {
                g.tick(16); g.push16(0x1E41); g.pc = 0x27C2; return;
            }
            0x1E41 => {
                g.tick(8); g.a = 0x08;
                g.tick(16); g.push16(0x1E46); g.pc = 0x3E7E; return;
            }
            0x1E46 => {
                g.tick(16); g.push16(0x1E49); g.pc = 0x531E; return;
            }
            0x1E49 => {
                g.tick(8); g.a = 0x02;
                g.tick(16); g.push16(0x1E4E); g.pc = 0x3E7E; return;
            }
            0x1E4E => {
                g.tick(16); g.push16(0x1E51); g.pc = 0x509D; return;
            }
            0x1E51 => {
                g.tick(16); g.push16(0x1E54); g.pc = 0x2FB7; return;
            }
            0x1E54 => {
                g.tick(12); g.a = g.read8(0xD121);
                g.tick(8); g.write8(0xFFB8, g.a);
                g.tick(12); g.write8(0x2000, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFF4F, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.ime = true; g.ime_delay = 0; g.pc = g.pop16(); return;
            }
            0x1E64 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFD6, g.a);
                g.pc = 0x1E68;
                if g.should_yield() { return; }
            }
            0x1E68 => {
                g.tick(4); g.pc = 0x1E69; g.do_halt(); return;
            }
            0x1E69 => {
                g.tick(8); g.a = g.read8(0xFFD6);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1E68;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1E6E;
                if g.should_yield() { return; }
                continue;
            }
            0x1E6E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1E6F => {
                g.tick(12); g.a = g.read8(0xD35C);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0x1EE6);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x1E7C;
                    return;
                }
                g.tick(8);
                g.pc = 0x1E7B;
                if g.should_yield() { return; }
                continue;
            }
            0x1E7B => {
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.pc = 0x1E7C;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_1e7c(g: &mut Gb) {
    loop {
        match g.pc {
            0x1E7C => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x1E88); g.pc = 0x3021; return;
            }
            0x1E88 => {
                g.tick(16); g.push16(0x1E8B); g.pc = 0x3040; return;
            }
            0x1E8B => {
                g.tick(16); g.push16(0x1E8E); g.pc = 0x3061; return;
            }
            0x1E8E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1E8F => {
                g.tick(12); g.set_hl(0x1EDD);
                g.tick(8); g.b = 0x04;
                g.tick(12);
                g.pc = 0x1E9B;
                if g.should_yield() { return; }
                continue;
            }
            0x1E96 => {
                g.tick(12); g.set_hl(0x1EEC);
                g.tick(8); g.b = 0x03;
                g.pc = 0x1E9B;
                if g.should_yield() { return; }
            }
            0x1E9B => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x1EA7); g.pc = 0x3021; return;
            }
            0x1EA7 => {
                g.tick(16); g.push16(0x1EAA); g.pc = 0x3040; return;
            }
            0x1EAA => {
                g.tick(16); g.push16(0x1EAD); g.pc = 0x3061; return;
            }
            0x1EAD => {
                g.tick(8); g.c = 0x08;
                g.tick(16); g.push16(0x1EB2); g.pc = 0x372F; return;
            }
            0x1EB2 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1E9B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1EB5;
                if g.should_yield() { return; }
                continue;
            }
            0x1EB5 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1EB6 => {
                g.tick(12); g.set_hl(0x1EE8);
                g.tick(8); g.b = 0x04;
                g.tick(12);
                g.pc = 0x1EC2;
                if g.should_yield() { return; }
                continue;
            }
            0x1EBD => {
                g.tick(12); g.set_hl(0x1EF1);
                g.tick(8); g.b = 0x03;
                g.pc = 0x1EC2;
                if g.should_yield() { return; }
            }
            0x1EC2 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x1ECE); g.pc = 0x3021; return;
            }
            0x1ECE => {
                g.tick(16); g.push16(0x1ED1); g.pc = 0x3040; return;
            }
            0x1ED1 => {
                g.tick(16); g.push16(0x1ED4); g.pc = 0x3061; return;
            }
            0x1ED4 => {
                g.tick(8); g.c = 0x08;
                g.tick(16); g.push16(0x1ED9); g.pc = 0x372F; return;
            }
            0x1ED9 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1EC2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1EDC;
                if g.should_yield() { return; }
                continue;
            }
            0x1EDC => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1EF5 => {
                g.tick(16); g.push16(0x1EF8); g.pc = 0x1F54; return;
            }
            0x1EF8 => {
                g.tick(12); g.set_hl(0xD479);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1F43;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1EFF;
                if g.should_yield() { return; }
                continue;
            }
            0x1EFE => {
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.pc = 0x1EFF;
                if g.should_yield() { return; }
            }
            0x1EFF => {
                g.tick(12); g.a = g.read8(0xD731);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x1F05;
                if g.should_yield() { return; }
                continue;
            }
            0x1F05 => {
                g.tick(12); g.a = g.read8(0xDA41);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x1F0A;
                if g.should_yield() { return; }
                continue;
            }
            0x1F0A => {
                g.tick(12); g.a = g.read8(0xDA44);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xDA44, g.a);
                g.tick(8); g.alu_cp(0x3C);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x1F14;
                if g.should_yield() { return; }
                continue;
            }
            0x1F14 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xDA44, g.a);
                g.tick(12); g.a = g.read8(0xDA43);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xDA43, g.a);
                g.tick(8); g.alu_cp(0x3C);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x1F22;
                if g.should_yield() { return; }
                continue;
            }
            0x1F22 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xDA43, g.a);
                g.tick(12); g.a = g.read8(0xDA42);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xDA42, g.a);
                g.tick(8); g.alu_cp(0x3C);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x1F30;
                if g.should_yield() { return; }
                continue;
            }
            0x1F30 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xDA42, g.a);
                g.tick(12); g.a = g.read8(0xDA40);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xDA40, g.a);
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x1F3E;
                if g.should_yield() { return; }
                continue;
            }
            0x1F3E => {
                g.tick(12); g.set_hl(0xD479);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.pc = 0x1F43;
                if g.should_yield() { return; }
            }
            0x1F43 => {
                g.tick(8); g.a = 0x3B;
                g.tick(12); g.write8(0xDA43, g.a);
                g.tick(12); g.write8(0xDA42, g.a);
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xDA40, g.a);
                g.tick(12); g.write8(0xDA41, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1F54 => {
                g.tick(12); g.a = g.read8(0xD139);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1F5E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1F5A;
                if g.should_yield() { return; }
                continue;
            }
            0x1F5A => {
                g.tick(8); g.a = 0xFF;
                g.tick(12);
                g.pc = 0x1F5F;
                if g.should_yield() { return; }
                continue;
            }
            0x1F5E => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.pc = 0x1F5F;
                if g.should_yield() { return; }
            }
            0x1F5F => {
                g.tick(12); g.write8(0xD139, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x1F64;
                if g.should_yield() { return; }
                continue;
            }
            0x1F64 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                g.a = g.a & 0xFD;
                g.tick(8);
                g.a = g.a & 0xFB;
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                g.tick(8);
                g.a = g.a & 0xDF;
                g.tick(12); g.write8(0xD72F, g.a);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x1F73;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_1f73(g: &mut Gb) {
    loop {
        match g.pc {
            0x1F73 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB3, g.a);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1F79 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xD499);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x2162;
                    return;
                }
                g.tick(12);
                g.pc = 0x1F85;
                if g.should_yield() { return; }
                continue;
            }
            0x1F85 => {
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1F9E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1F8A;
                if g.should_yield() { return; }
                continue;
            }
            0x1F8A => {
                g.tick(8); g.a = g.read8(0xFF01);
                g.tick(8); g.write8(0xFFAD, g.a);
                g.tick(8); g.a = g.read8(0xFFAC);
                g.tick(8); g.write8(0xFF01, g.a);
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1FBE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1F98;
                if g.should_yield() { return; }
                continue;
            }
            0x1F98 => {
                g.tick(8); g.a = 0x80;
                g.tick(8); g.write8(0xFF02, g.a);
                g.tick(12);
                g.pc = 0x1FBE;
                if g.should_yield() { return; }
                continue;
            }
            0x1F9E => {
                g.tick(8); g.a = g.read8(0xFF01);
                g.tick(8); g.write8(0xFFAD, g.a);
                g.tick(8); g.write8(0xFFAA, g.a);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1FBB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1FA8;
                if g.should_yield() { return; }
                continue;
            }
            0x1FA8 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF01, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFF04, g.a);
                g.pc = 0x1FAF;
                if g.should_yield() { return; }
            }
            0x1FAF => {
                g.tick(8); g.a = g.read8(0xFF04);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1FAF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1FB5;
                if g.should_yield() { return; }
                continue;
            }
            0x1FB5 => {
                g.tick(8); g.a = 0x80;
                g.tick(8); g.write8(0xFF02, g.a);
                g.tick(12);
                g.pc = 0x1FBE;
                if g.should_yield() { return; }
                continue;
            }
            0x1FBB => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF01, g.a);
                g.pc = 0x1FBE;
                if g.should_yield() { return; }
            }
            0x1FBE => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFA9, g.a);
                g.tick(8); g.a = 0xFE;
                g.tick(8); g.write8(0xFFAC, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.ime = true; g.ime_delay = 0; g.pc = g.pop16(); return;
            }
            0x1FCB => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFAB, g.a);
                g.pc = 0x1FCF;
                if g.should_yield() { return; }
            }
            0x1FCF => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFFAC, g.a);
                g.tick(16); g.push16(0x1FD5); g.pc = 0x1FF6; return;
            }
            0x1FD5 => {
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.a = 0x30;
                g.pc = 0x1FDA;
                if g.should_yield() { return; }
            }
            0x1FDA => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1FDA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1FDD;
                if g.should_yield() { return; }
                continue;
            }
            0x1FDD => {
                g.tick(8); g.a = g.read8(0xFFAB);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1FEE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1FE4;
                if g.should_yield() { return; }
                continue;
            }
            0x1FE4 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.alu_cp(0xFD);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1FCF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1FE9;
                if g.should_yield() { return; }
                continue;
            }
            0x1FE9 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFAB, g.a);
                g.tick(12);
                g.pc = 0x1FCF;
                if g.should_yield() { return; }
                continue;
            }
            0x1FEE => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1FCF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1FF5;
                if g.should_yield() { return; }
                continue;
            }
            0x1FF5 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1FF6 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFA9, g.a);
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2003;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1FFF;
                if g.should_yield() { return; }
                continue;
            }
            0x1FFF => {
                g.tick(8); g.a = 0x81;
                g.tick(8); g.write8(0xFF02, g.a);
                g.pc = 0x2003;
                if g.should_yield() { return; }
            }
            0x2003 => {
                g.tick(8); g.a = g.read8(0xFFA9);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x204D;
                    return;
                }
                g.tick(8);
                g.pc = 0x2008;
                if g.should_yield() { return; }
                continue;
            }
            0x2008 => {
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2028;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x200E;
                if g.should_yield() { return; }
                continue;
            }
            0x200E => {
                g.tick(16); g.push16(0x2011); g.pc = 0x2093; return;
            }
            0x2011 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2028;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2013;
                if g.should_yield() { return; }
                continue;
            }
            0x2013 => {
                g.tick(16); g.push16(0x2016); g.pc = 0x208D; return;
            }
            0x2016 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCC48);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x201F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x201D;
                if g.should_yield() { return; }
                continue;
            }
            0x201D => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.pc = 0x201F;
                if g.should_yield() { return; }
            }
            0x201F => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x2023); g.pc = 0x2093; return;
            }
            0x2023 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2003;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2025;
                if g.should_yield() { return; }
                continue;
            }
            0x2025 => {
                g.tick(16);
                g.pc = 0x209B;
                return;
            }
            0x2028 => {
                g.tick(8); g.a = g.read8(0xFFFF);
                g.tick(8); g.alu_and(0x0F);
                g.tick(8); g.alu_cp(0x08);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2003;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2030;
                if g.should_yield() { return; }
                continue;
            }
            0x2030 => {
                g.tick(12); g.a = g.read8(0xD073);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD073, g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2003;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2039;
                if g.should_yield() { return; }
                continue;
            }
            0x2039 => {
                g.tick(12); g.a = g.read8(0xD074);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD074, g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2003;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2042;
                if g.should_yield() { return; }
                continue;
            }
            0x2042 => {
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x204D;
                    return;
                }
                g.tick(8);
                g.pc = 0x2048;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_2048(g: &mut Gb) {
    loop {
        match g.pc {
            0x2048 => {
                g.tick(8); g.a = 0xFF;
                g.pc = 0x204A;
                if g.should_yield() { return; }
            }
            0x204A => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x204A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x204D;
                if g.should_yield() { return; }
                continue;
            }
            0x204D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFA9, g.a);
                g.tick(8); g.a = g.read8(0xFFFF);
                g.tick(8); g.alu_and(0x0F);
                g.tick(8); g.alu_sub(0x08);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2060;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2058;
                if g.should_yield() { return; }
                continue;
            }
            0x2058 => {
                g.tick(12); g.write8(0xD073, g.a);
                g.tick(8); g.a = 0x50;
                g.tick(12); g.write8(0xD074, g.a);
                g.pc = 0x2060;
                if g.should_yield() { return; }
            }
            0x2060 => {
                g.tick(8); g.a = g.read8(0xFFAD);
                g.tick(8); g.alu_cp(0xFE);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x2065;
                if g.should_yield() { return; }
                continue;
            }
            0x2065 => {
                g.tick(16); g.push16(0x2068); g.pc = 0x2093; return;
            }
            0x2068 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x207B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x206A;
                if g.should_yield() { return; }
                continue;
            }
            0x206A => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCC48);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2075;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2074;
                if g.should_yield() { return; }
                continue;
            }
            0x2074 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.pc = 0x2075;
                if g.should_yield() { return; }
            }
            0x2075 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x2079); g.pc = 0x2093; return;
            }
            0x2079 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x209B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x207B;
                if g.should_yield() { return; }
                continue;
            }
            0x207B => {
                g.tick(8); g.a = g.read8(0xFFFF);
                g.tick(8); g.alu_and(0x0F);
                g.tick(8); g.alu_cp(0x08);
                g.tick(8); g.a = 0xFE;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x2084;
                if g.should_yield() { return; }
                continue;
            }
            0x2084 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFFAC, g.a);
                g.tick(16); g.push16(0x208A); g.pc = 0x1E64; return;
            }
            0x208A => {
                g.tick(16);
                g.pc = 0x1FF6;
                return;
            }
            0x208D => {
                g.tick(8); g.a = 0x0F;
                g.pc = 0x208F;
                if g.should_yield() { return; }
            }
            0x208F => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x208F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2092;
                if g.should_yield() { return; }
                continue;
            }
            0x2092 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2093 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCC47);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x209B => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC47, g.a);
                g.tick(12); g.write8(0xCC48, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x20A3 => {
                g.tick(12); g.set_hl(0xCC42);
                g.tick(12); g.set_de(0xCC3D);
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFAB, g.a);
                g.pc = 0x20AF;
                if g.should_yield() { return; }
            }
            0x20AF => {
                g.tick(16); g.push16(0x20B2); g.pc = 0x1E64; return;
            }
            0x20B2 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFFAC, g.a);
                g.tick(16); g.push16(0x20B8); g.pc = 0x1FF6; return;
            }
            0x20B8 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFFAB);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = 0x00;
                g.tick(8); g.write8(0xFFAB, g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x20AF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x20C3;
                if g.should_yield() { return; }
                continue;
            }
            0x20C3 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x20AF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x20C9;
                if g.should_yield() { return; }
                continue;
            }
            0x20C9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x20CA => {
                g.tick(16); g.push16(0x20CD); g.pc = 0x370F; return;
            }
            0x20CD => {
                g.tick(12); g.set_hl(0x4B89);
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x20D5); g.pc = 0x3E84; return;
            }
            0x20D5 => {
                g.tick(16); g.push16(0x20D8); g.pc = 0x20DB; return;
            }
            0x20D8 => {
                g.tick(16);
                g.pc = 0x371B;
                return;
            }
            0x20DB => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCC3E, g.a);
                g.pc = 0x20E0;
                if g.should_yield() { return; }
            }
            0x20E0 => {
                g.tick(16); g.push16(0x20E3); g.pc = 0x211F; return;
            }
            0x20E3 => {
                g.tick(16); g.push16(0x20E6); g.pc = 0x1E64; return;
            }
            0x20E6 => {
                g.tick(16); g.push16(0x20E9); g.pc = 0x2093; return;
            }
            0x20E9 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x20FC;
                    return;
                }
                g.tick(8);
                g.pc = 0x20EB;
                if g.should_yield() { return; }
                continue;
            }
            0x20EB => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCC48);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x20FB;
                    return;
                }
                g.tick(8);
                g.pc = 0x20F2;
                if g.should_yield() { return; }
                continue;
            }
            0x20F2 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x20FB;
                    return;
                }
                g.tick(8);
                g.pc = 0x20F6;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_20f6(g: &mut Gb) {
    loop {
        match g.pc {
            0x20F6 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16);
                g.pc = 0x209B;
                return;
            }
            0x20FB => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x20FC;
                if g.should_yield() { return; }
            }
            0x20FC => {
                g.tick(12); g.a = g.read8(0xCC3E);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x20E0;
                    return;
                }
                g.tick(8);
                g.pc = 0x2102;
                if g.should_yield() { return; }
                continue;
            }
            0x2102 => {
                g.tick(8); g.b = 0x0A;
                g.pc = 0x2104;
                if g.should_yield() { return; }
            }
            0x2104 => {
                g.tick(16); g.push16(0x2107); g.pc = 0x1E64; return;
            }
            0x2107 => {
                g.tick(16); g.push16(0x210A); g.pc = 0x211F; return;
            }
            0x210A => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2104;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x210D;
                if g.should_yield() { return; }
                continue;
            }
            0x210D => {
                g.tick(8); g.b = 0x0A;
                g.pc = 0x210F;
                if g.should_yield() { return; }
            }
            0x210F => {
                g.tick(16); g.push16(0x2112); g.pc = 0x1E64; return;
            }
            0x2112 => {
                g.tick(16); g.push16(0x2115); g.pc = 0x2149; return;
            }
            0x2115 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x210F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2118;
                if g.should_yield() { return; }
                continue;
            }
            0x2118 => {
                g.tick(12); g.a = g.read8(0xCC3E);
                g.tick(12); g.write8(0xCC3D, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2119 => {
                g.tick(8); g.a = 0xCC;
                g.tick(12); g.write8(0xCC3D, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x211F => {
                g.tick(16); g.push16(0x2122); g.pc = 0x2133; return;
            }
            0x2122 => {
                g.tick(12); g.a = g.read8(0xCC42);
                g.tick(8); g.alu_add(0x60);
                g.tick(8); g.write8(0xFFAC, g.a);
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2133;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x212F;
                if g.should_yield() { return; }
                continue;
            }
            0x212F => {
                g.tick(8); g.a = 0x81;
                g.tick(8); g.write8(0xFF02, g.a);
                g.pc = 0x2133;
                if g.should_yield() { return; }
            }
            0x2133 => {
                g.tick(8); g.a = g.read8(0xFFAD);
                g.tick(12); g.write8(0xCC3D, g.a);
                g.tick(8); g.alu_and(0xF0);
                g.tick(8); g.alu_cp(0x60);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x213D;
                if g.should_yield() { return; }
                continue;
            }
            0x213D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFAD, g.a);
                g.tick(12); g.a = g.read8(0xCC3D);
                g.tick(8); g.alu_and(0x0F);
                g.tick(12); g.write8(0xCC3E, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2149 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFAC, g.a);
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x02);
                g.pc = 0x2150;
                if g.should_yield() { return; }
            }
            0x2150 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x2151;
                if g.should_yield() { return; }
                continue;
            }
            0x2151 => {
                g.tick(8); g.a = 0x81;
                g.tick(8); g.write8(0xFF02, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2156 => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF01, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFAD, g.a);
                g.tick(8); g.a = 0x80;
                g.tick(8); g.write8(0xFF02, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2162 => {
                g.tick(16); g.push16(0x2165); g.pc = 0x2FA7; return;
            }
            0x2165 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.ime = true; g.ime_delay = 0; g.pc = g.pop16(); return;
            }
            0x216A => {
                g.tick(8); g.ime = true; g.ime_delay = 0; g.pc = g.pop16(); return;
            }
            0x216B => {
                g.tick(16); g.push16(0x216E); g.pc = 0x373E; return;
            }
            0x216E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.write8(0xCFC9, g.a);
                g.tick(12);
                g.pc = 0x2188;
                if g.should_yield() { return; }
                continue;
            }
            0x2176 => {
                g.tick(8); g.c = 0x0A;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.a = g.read8(0xD72D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2188;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2181;
                if g.should_yield() { return; }
                continue;
            }
            0x2181 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFC9, g.a);
                g.tick(8); g.c = 0x08;
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.pc = 0x2188;
                if g.should_yield() { return; }
            }
            0x2188 => {
                g.tick(12); g.a = g.read8(0xD6FF);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x21AC;
                    return;
                }
                g.tick(8);
                g.pc = 0x218E;
                if g.should_yield() { return; }
                continue;
            }
            0x218E => {
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x219B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2192;
                if g.should_yield() { return; }
                continue;
            }
            0x2192 => {
                g.tick(16); g.push16(0x2195); g.pc = 0x21C8; return;
            }
            0x2195 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x21AC;
                    return;
                }
                g.tick(8);
                g.pc = 0x2197;
                if g.should_yield() { return; }
                continue;
            }
            0x2197 => {
                g.tick(8); g.a = 0xD2;
                g.tick(12);
                g.pc = 0x219D;
                if g.should_yield() { return; }
                continue;
            }
            0x219B => {
                g.tick(8); g.a = 0xD6;
                g.pc = 0x219D;
                if g.should_yield() { return; }
            }
            0x219D => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = 0x1F;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x21A7;
                    return;
                }
                g.tick(8);
                g.pc = 0x21A4;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_21a4(g: &mut Gb) {
    loop {
        match g.pc {
            0x21A4 => {
                g.tick(12); g.write8(0xC0EF, g.a);
                g.pc = 0x21A7;
                if g.should_yield() { return; }
            }
            0x21A7 => {
                g.tick(12); g.write8(0xC0F0, g.a);
                g.tick(12);
                g.pc = 0x21B5;
                if g.should_yield() { return; }
                continue;
            }
            0x21AC => {
                g.tick(12); g.a = g.read8(0xD35A);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16); g.push16(0x21B3); g.pc = 0x21F5; return;
            }
            0x21B3 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x21BA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x21B5;
                if g.should_yield() { return; }
                continue;
            }
            0x21B5 => {
                g.tick(12); g.a = g.read8(0xCFC9);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x21BA;
                if g.should_yield() { return; }
                continue;
            }
            0x21BA => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xCFC6, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCFC9, g.a);
                g.tick(12); g.write8(0xC0EE, g.a);
                g.pc = 0x21C5;
                if g.should_yield() { return; }
            }
            0x21C5 => {
                g.tick(16);
                g.pc = 0x2238;
                if g.should_yield() { return; }
                continue;
            }
            0x21C8 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x22);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x21E1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x21CF;
                if g.should_yield() { return; }
                continue;
            }
            0x21CF => {
                g.tick(8); g.alu_cp(0x6C);
                g.pc = 0x21D1;
                if g.should_yield() { return; }
            }
            0x21D1 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x21E1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x21D3;
                if g.should_yield() { return; }
                continue;
            }
            0x21D3 => {
                g.tick(8); g.alu_cp(0xC2);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x21E1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x21D7;
                if g.should_yield() { return; }
                continue;
            }
            0x21D7 => {
                g.tick(8); g.alu_cp(0xC6);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x21E1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x21DB;
                if g.should_yield() { return; }
                continue;
            }
            0x21DB => {
                g.tick(8); g.alu_cp(0x09);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x21E1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x21DF;
                if g.should_yield() { return; }
                continue;
            }
            0x21DF => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x21E1 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x21E3 => {
                g.tick(8); g.c = 0x06;
                g.pc = 0x21E5;
                if g.should_yield() { return; }
            }
            0x21E5 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.b = 0x02;
                g.tick(12); g.set_hl(0x509D);
                g.tick(16); g.push16(0x21EF); g.pc = 0x3E84; return;
            }
            0x21EF => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x21E5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x21F4;
                if g.should_yield() { return; }
                continue;
            }
            0x21F4 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x21F5 => {
                g.tick(12); g.a = g.read8(0xD35B);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xC0EF);
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2204;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x21FF;
                if g.should_yield() { return; }
                continue;
            }
            0x21FF => {
                g.tick(12); g.write8(0xC0F0, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2204 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(4); let v_t = g.e; g.a = v_t;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x220C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2209;
                if g.should_yield() { return; }
                continue;
            }
            0x2209 => {
                g.tick(12); g.write8(0xC0EF, g.a);
                g.pc = 0x220C;
                if g.should_yield() { return; }
            }
            0x220C => {
                g.tick(12); g.write8(0xC0F0, g.a);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2211 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.write8(0xC0EE, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFC6, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xC0EF, g.a);
                g.tick(12); g.write8(0xC0F0, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12);
                g.pc = 0x2238;
                if g.should_yield() { return; }
                continue;
            }
            0x2233 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xC0EE, g.a);
                g.pc = 0x2238;
                if g.should_yield() { return; }
            }
            0x2238 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x223C;
                if g.should_yield() { return; }
            }
            0x223C => {
                g.tick(12); g.a = g.read8(0xC0EE);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x224F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2242;
                if g.should_yield() { return; }
                continue;
            }
            0x2242 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC02A, g.a);
                g.tick(12); g.write8(0xC02B, g.a);
                g.tick(12); g.write8(0xC02C, g.a);
                g.tick(12); g.write8(0xC02D, g.a);
                g.pc = 0x224F;
                if g.should_yield() { return; }
            }
            0x224F => {
                g.tick(12); g.a = g.read8(0xCFC6);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x226A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2255;
                if g.should_yield() { return; }
                continue;
            }
            0x2255 => {
                g.tick(12); g.a = g.read8(0xC0EE);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2284;
                    return;
                }
                g.tick(8);
                g.pc = 0x225B;
                if g.should_yield() { return; }
                continue;
            }
            0x225B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC0EE, g.a);
                g.tick(12); g.a = g.read8(0xCFC9);
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2273;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2266;
                if g.should_yield() { return; }
                continue;
            }
            0x2266 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFC6, g.a);
                g.pc = 0x226A;
                if g.should_yield() { return; }
            }
            0x226A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC0EE, g.a);
                g.tick(16); g.push16(0x2271); g.pc = 0x22EC; return;
            }
            0x2271 => {
                g.tick(12);
                g.pc = 0x2284;
                return;
            }
            0x2273 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCFC9, g.a);
                g.tick(12); g.a = g.read8(0xCFC6);
                g.tick(12); g.write8(0xCFC7, g.a);
                g.tick(12); g.write8(0xCFC8, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCFC6, g.a);
                g.pc = 0x2284;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_2284(g: &mut Gb) {
    loop {
        match g.pc {
            0x2284 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2288 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xC0EF);
                g.tick(16); g.push16(0x2291); g.pc = 0x3E7E; return;
            }
            0x2291 => {
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0xC006);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x22A8); g.pc = 0x3E7E; return;
            }
            0x22A8 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x22AA => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x08;
                g.tick(16); g.push16(0x22B5); g.pc = 0x3E7E; return;
            }
            0x22B5 => {
                g.tick(16); g.push16(0x22B8); g.pc = 0x59F8; return;
            }
            0x22B8 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x22BC); g.pc = 0x3E7E; return;
            }
            0x22BC => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x22C0 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x08;
                g.tick(16); g.push16(0x22CB); g.pc = 0x3E7E; return;
            }
            0x22CB => {
                g.tick(16); g.push16(0x22CE); g.pc = 0x5AB7; return;
            }
            0x22CE => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x22D2); g.pc = 0x3E7E; return;
            }
            0x22D2 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x22D6 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x08;
                g.tick(16); g.push16(0x22E1); g.pc = 0x3E7E; return;
            }
            0x22E1 => {
                g.tick(16); g.push16(0x22E4); g.pc = 0x5B3F; return;
            }
            0x22E4 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x22E8); g.pc = 0x3E7E; return;
            }
            0x22E8 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x22EC => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xC0EF);
                g.tick(16); g.push16(0x22F5); g.pc = 0x3E7E; return;
            }
            0x22F5 => {
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x22FF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x22F9;
                if g.should_yield() { return; }
                continue;
            }
            0x22F9 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x22FD); g.pc = 0x584E; return;
            }
            0x22FD => {
                g.tick(12);
                g.pc = 0x2317;
                if g.should_yield() { return; }
                continue;
            }
            0x22FF => {
                g.tick(8); g.alu_cp(0x08);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2309;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2303;
                if g.should_yield() { return; }
                continue;
            }
            0x2303 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x2307); g.pc = 0x58BB; return;
            }
            0x2307 => {
                g.tick(12);
                g.pc = 0x2317;
                if g.should_yield() { return; }
                continue;
            }
            0x2309 => {
                g.tick(8); g.alu_cp(0x1F);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2313;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x230D;
                if g.should_yield() { return; }
                continue;
            }
            0x230D => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x2311); g.pc = 0x510D; return;
            }
            0x2311 => {
                g.tick(12);
                g.pc = 0x2317;
                if g.should_yield() { return; }
                continue;
            }
            0x2313 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x2317); g.pc = 0x6BD4; return;
            }
            0x2317 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x231B); g.pc = 0x3E7E; return;
            }
            0x231B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x231C => {
                g.tick(12); g.a = g.read8(0xCFCA);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x2321;
                if g.should_yield() { return; }
                continue;
            }
            0x2321 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x2329); g.pc = 0x3E7E; return;
            }
            0x2329 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16); g.push16(0x2331); g.pc = 0x4BB7; return;
            }
            0x2331 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x233A); g.pc = 0x3E7E; return;
            }
            0x233A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x23CD => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.alu_add_hl(g.sp);
                g.tick(8); g.push16(0x23D1); g.pc = 0x0038; return;
            }
            0x23D1 => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x23D2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_23d2(g: &mut Gb) {
    loop {
        match g.pc {
            0x23D2 => {
                g.tick(12); g.set_hl(0x23D1);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x23F8 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x2400); g.pc = 0x3E7E; return;
            }
            0x2400 => {
                g.tick(8); g.a = 0x00;
                g.tick(16); g.push16(0x2405); g.pc = 0x3E99; return;
            }
            0x2405 => {
                g.tick(16); g.push16(0x2408); g.pc = 0x2410; return;
            }
            0x2408 => {
                g.tick(16); g.push16(0x240B); g.pc = 0x3EA9; return;
            }
            0x240B => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x240F); g.pc = 0x3E7E; return;
            }
            0x240F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2410 => {
                g.tick(12); g.set_hl(0xA188);
                g.tick(8); g.c = 0x10;
                g.tick(8); g.b = 0x03;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x241B); g.pc = 0x166E; return;
            }
            0x241B => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD0A5, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD0A6, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD0A0, g.a);
                g.tick(12); g.write8(0xD0A1, g.a);
                g.tick(12); g.write8(0xD0A7, g.a);
                g.tick(16); g.push16(0x2432); g.pc = 0x2581; return;
            }
            0x2432 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(12); g.write8(0xD0A3, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(12); g.write8(0xD0A2, g.a);
                g.tick(16); g.push16(0x2449); g.pc = 0x2566; return;
            }
            0x243D => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(12); g.write8(0xD0A2, g.a);
                g.tick(16); g.push16(0x2449); g.pc = 0x2566; return;
            }
            0x2449 => {
                g.tick(12); g.write8(0xD0A7, g.a);
                g.pc = 0x244C;
                if g.should_yield() { return; }
            }
            0x244C => {
                g.tick(12); g.set_hl(0xA188);
                g.tick(12); g.a = g.read8(0xD0A7);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2459;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2456;
                if g.should_yield() { return; }
                continue;
            }
            0x2456 => {
                g.tick(12); g.set_hl(0xA310);
                g.pc = 0x2459;
                if g.should_yield() { return; }
            }
            0x2459 => {
                g.tick(16); g.push16(0x245C); g.pc = 0x278D; return;
            }
            0x245C => {
                g.tick(12); g.a = g.read8(0xD0A7);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2470;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2463;
                if g.should_yield() { return; }
                continue;
            }
            0x2463 => {
                g.tick(16); g.push16(0x2466); g.pc = 0x2566; return;
            }
            0x2466 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x246D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2469;
                if g.should_yield() { return; }
                continue;
            }
            0x2469 => {
                g.tick(16); g.push16(0x246C); g.pc = 0x2566; return;
            }
            0x246C => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x246D;
                if g.should_yield() { return; }
            }
            0x246D => {
                g.tick(12); g.write8(0xD0A8, g.a);
                g.pc = 0x2470;
                if g.should_yield() { return; }
            }
            0x2470 => {
                g.tick(16); g.push16(0x2473); g.pc = 0x2566; return;
            }
            0x2473 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x248B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2476;
                if g.should_yield() { return; }
                continue;
            }
            0x2476 => {
                g.tick(16); g.push16(0x2479); g.pc = 0x2566; return;
            }
            0x2479 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16); g.push16(0x247D); g.pc = 0x2566; return;
            }
            0x247D => {
                g.tick(8);
                let v_r = g.cb_sla(g.c); g.c = v_r;
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x248B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2483;
                if g.should_yield() { return; }
                continue;
            }
            0x2483 => {
                g.tick(16); g.push16(0x2486); g.pc = 0x253F; return;
            }
            0x2486 => {
                g.tick(16); g.push16(0x2489); g.pc = 0x24CE; return;
            }
            0x2489 => {
                g.tick(12);
                g.pc = 0x2476;
                if g.should_yield() { return; }
                continue;
            }
            0x248B => {
                g.tick(8); g.c = 0x00;
                g.pc = 0x248D;
                if g.should_yield() { return; }
            }
            0x248D => {
                g.tick(16); g.push16(0x2490); g.pc = 0x2566; return;
            }
            0x2490 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2496;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2493;
                if g.should_yield() { return; }
                continue;
            }
            0x2493 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(12);
                g.pc = 0x248D;
                if g.should_yield() { return; }
                continue;
            }
            0x2496 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(12); g.set_hl(0x2595);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x24A0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x249F;
                if g.should_yield() { return; }
                continue;
            }
            0x249F => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x24A0;
                if g.should_yield() { return; }
            }
            0x24A0 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(8); g.e = 0x00;
                g.tick(4); let v_t = g.e; g.d = v_t;
                g.pc = 0x24A8;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

