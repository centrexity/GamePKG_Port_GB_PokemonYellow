// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x00 (part 2).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_00_0dc9(g: &mut Gb) {
    loop {
        match g.pc {
            0x0DC9 => {
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8);
                g.a = g.a & 0x7F;
                g.tick(12); g.write8(0xD366, g.a);
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(8);
                let v_t = g.b; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x0DD7;
                if g.should_yield() { return; }
                continue;
            }
            0x0DD7 => {
                g.tick(16); g.push16(0x0DDA); g.pc = 0x0FA7; return;
            }
            0x0DDA => {
                g.tick(12); g.set_de(0xD366);
                g.tick(8); g.c = 0x0A;
                g.pc = 0x0DDF;
                if g.should_yield() { return; }
            }
            0x0DDF => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0DDF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0DE5;
                if g.should_yield() { return; }
                continue;
            }
            0x0DE5 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xD370, g.a);
                g.tick(12); g.write8(0xD37B, g.a);
                g.tick(12); g.write8(0xD386, g.a);
                g.tick(12); g.write8(0xD391, g.a);
                g.tick(12); g.a = g.read8(0xD36F);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8);
                let v_t = g.b; g.cb_bit(3, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0E01;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0DFB;
                if g.should_yield() { return; }
                continue;
            }
            0x0DFB => {
                g.tick(12); g.set_de(0xD370);
                g.tick(16); g.push16(0x0E01); g.pc = 0x0EAA; return;
            }
            0x0E01 => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0E0B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0E05;
                if g.should_yield() { return; }
                continue;
            }
            0x0E02 => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0E0B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0E05;
                if g.should_yield() { return; }
                continue;
            }
            0x0E05 => {
                g.tick(12); g.set_de(0xD37B);
                g.tick(16); g.push16(0x0E0B); g.pc = 0x0EAA; return;
            }
            0x0E0A => {
                g.tick(8); g.c = 0xCB;
                g.tick(4); let v_t = g.b; g.c = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0E15;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0E0F;
                if g.should_yield() { return; }
                continue;
            }
            0x0E0B => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0E15;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0E0F;
                if g.should_yield() { return; }
                continue;
            }
            0x0E0F => {
                g.tick(12); g.set_de(0xD386);
                g.tick(16); g.push16(0x0E15); g.pc = 0x0EAA; return;
            }
            0x0E13 => {
                g.tick(4); let v_t = g.d; g.alu_xor(v_t);
                g.tick(8); g.c = 0xCB;
                g.tick(4);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0E1F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0E19;
                if g.should_yield() { return; }
                continue;
            }
            0x0E15 => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0E1F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0E19;
                if g.should_yield() { return; }
                continue;
            }
            0x0E19 => {
                g.tick(12); g.set_de(0xD391);
                g.tick(16); g.push16(0x0E1F); g.pc = 0x0EAA; return;
            }
            0x0E1F => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD3A8, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD3A9, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xD3A8);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD3A9);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.set_de(0xD3AC);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD3AD, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0E4B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0E3C;
                if g.should_yield() { return; }
                continue;
            }
            0x0E3C => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_de(0xD3AE);
                g.pc = 0x0E40;
                if g.should_yield() { return; }
            }
            0x0E40 => {
                g.tick(8); g.b = 0x04;
                g.pc = 0x0E42;
                if g.should_yield() { return; }
            }
            0x0E42 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0E42;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0E48;
                if g.should_yield() { return; }
                continue;
            }
            0x0E48 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0E40;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0E4B;
                if g.should_yield() { return; }
                continue;
            }
            0x0E4B => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD4AF, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0E55;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0E52;
                if g.should_yield() { return; }
                continue;
            }
            0x0E52 => {
                g.tick(16); g.push16(0x0E55); g.pc = 0x0EB3; return;
            }
            0x0E55 => {
                g.tick(12); g.a = g.read8(0xD72D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0E5F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0E5C;
                if g.should_yield() { return; }
                continue;
            }
            0x0E5C => {
                g.tick(16); g.push16(0x0E5F); g.pc = 0x1006; return;
            }
            0x0E5F => {
                g.tick(8); g.a = 0x19;
                g.tick(16); g.push16(0x0E64); g.pc = 0x3EB4; return;
            }
            0x0E64 => {
                g.tick(12); g.a = g.read8(0xD72D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0E73;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0E6B;
                if g.should_yield() { return; }
                continue;
            }
            0x0E6B => {
                g.tick(12); g.set_hl(0x44FA);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x0E73); g.pc = 0x3E84; return;
            }
            0x0E73 => {
                g.tick(12); g.set_hl(0x4B62);
                g.tick(8); g.b = 0x03;
                g.tick(16); g.push16(0x0E7B); g.pc = 0x3E84; return;
            }
            0x0E7B => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xD367);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(12); g.write8(0xD523, g.a);
                g.tick(12); g.a = g.read8(0xD368);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(12); g.write8(0xD524, g.a);
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x3F;
                g.tick(16); g.push16(0x0E98); g.pc = 0x3E7E; return;
            }
            0x0E98 => {
                g.tick(12); g.set_hl(0x4000);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD35A, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD35B, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x0EA9); g.pc = 0x3E7E; return;
            }
            0x0EA9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0EAA => {
                g.tick(8); g.c = 0x0B;
                g.pc = 0x0EAC;
                if g.should_yield() { return; }
            }
            0x0EAC => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0EAC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0EB2;
                if g.should_yield() { return; }
                continue;
            }
            0x0EB2 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0EB3 => {
                g.tick(12); g.set_de(0xD4B0);
                g.tick(12); g.set_bc(0xD4D0);
                g.tick(12); g.a = g.read8(0xD4AF);
                g.pc = 0x0EBC;
                if g.should_yield() { return; }
            }
            0x0EBC => {
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0EBC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0ECA;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_0eca(g: &mut Gb) {
    loop {
        match g.pc {
            0x0ECA => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0ECB => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x0ED1); g.pc = 0x0061; return;
            }
            0x0ED1 => {
                g.tick(16); g.push16(0x0ED4); g.pc = 0x0F56; return;
            }
            0x0ED4 => {
                g.tick(16); g.push16(0x0ED7); g.pc = 0x36A3; return;
            }
            0x0ED7 => {
                g.tick(16); g.push16(0x0EDA); g.pc = 0x0DAB; return;
            }
            0x0EDA => {
                g.tick(16); g.push16(0x0EDD); g.pc = 0x3DBA; return;
            }
            0x0EDD => {
                g.tick(16); g.push16(0x0EE0); g.pc = 0x0F0C; return;
            }
            0x0EE0 => {
                g.tick(16); g.push16(0x0EE3); g.pc = 0x0F70; return;
            }
            0x0EE3 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16); g.push16(0x0EEB); g.pc = 0x007B; return;
            }
            0x0EEB => {
                g.tick(8); g.b = 0x09;
                g.tick(16); g.push16(0x0EF0); g.pc = 0x3E05; return;
            }
            0x0EF0 => {
                g.tick(16); g.push16(0x0EF3); g.pc = 0x07D7; return;
            }
            0x0EF3 => {
                g.tick(12); g.a = g.read8(0xD731);
                g.tick(8); g.alu_and(0x18);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0F07;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0EFA;
                if g.should_yield() { return; }
                continue;
            }
            0x0EFA => {
                g.tick(12); g.a = g.read8(0xD732);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0F07;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0F01;
                if g.should_yield() { return; }
                continue;
            }
            0x0F01 => {
                g.tick(16); g.push16(0x0F04); g.pc = 0x21E3; return;
            }
            0x0F04 => {
                g.tick(16); g.push16(0x0F07); g.pc = 0x2176; return;
            }
            0x0F07 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x0F0B); g.pc = 0x3E7E; return;
            }
            0x0F0B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0F0C => {
                g.tick(16); g.push16(0x0F0F); g.pc = 0x083C; return;
            }
            0x0F0F => {
                g.tick(16); g.push16(0x0F12); g.pc = 0x0828; return;
            }
            0x0F12 => {
                g.tick(16); g.push16(0x0F15); g.pc = 0x0B06; return;
            }
            0x0F15 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0F3D => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(16); g.push16(0x0F46); g.pc = 0x0F8B; return;
            }
            0x0F46 => {
                g.tick(16); g.push16(0x0F49); g.pc = 0x083C; return;
            }
            0x0F49 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x0F4D); g.pc = 0x3E7E; return;
            }
            0x0F4D => {
                g.tick(12); g.set_hl(0x42DA);
                g.tick(8); g.b = 0x3C;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x0F56 => {
                g.tick(8); g.a = 0x98;
                g.tick(12); g.write8(0xD526, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD525, g.a);
                g.tick(8); g.write8(0xFFAF, g.a);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(12); g.write8(0xCFC4, g.a);
                g.tick(12); g.write8(0xD118, g.a);
                g.tick(12); g.write8(0xD3A7, g.a);
                g.tick(12); g.write8(0xD119, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0F70 => {
                g.tick(12); g.set_de(0x9800);
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(8); g.b = 0x12;
                g.pc = 0x0F78;
                if g.should_yield() { return; }
            }
            0x0F78 => {
                g.tick(8); g.c = 0x14;
                g.pc = 0x0F7A;
                if g.should_yield() { return; }
            }
            0x0F7A => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0F7A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0F80;
                if g.should_yield() { return; }
                continue;
            }
            0x0F80 => {
                g.tick(8); g.a = 0x0C;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x0F87;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0F86;
                if g.should_yield() { return; }
                continue;
            }
            0x0F86 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x0F87;
                if g.should_yield() { return; }
            }
            0x0F87 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0F78;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0F8A;
                if g.should_yield() { return; }
                continue;
            }
            0x0F8A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0F8B => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.a = 0x3F;
                g.tick(16); g.push16(0x0F95); g.pc = 0x35D9; return;
            }
            0x0F95 => {
                g.tick(12); g.set_hl(0x43E4);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFFE8, g.a);
                g.tick(16); g.push16(0x0F9F); g.pc = 0x35E8; return;
            }
            0x0F9F => {
                g.tick(8); g.a = g.read8(0xFFE8);
                g.tick(16); g.push16(0x0FA4); g.pc = 0x3E7E; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_0fa4(g: &mut Gb) {
    loop {
        match g.pc {
            0x0FA4 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0FA7 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x3F;
                g.tick(16); g.push16(0x0FAF); g.pc = 0x3E7E; return;
            }
            0x0FAF => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x41F2);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16);
                g.pc = 0x3E7E;
                return;
            }
            0x0FC3 => {
                g.tick(8); g.a = 0x1E;
                g.tick(12); g.write8(0xD139, g.a);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_or(0x26);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0FD0 => {
                g.tick(12); g.set_hl(0xD727);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0FD6 => {
                g.tick(8); g.b = 0x05;
                g.tick(12); g.set_hl(0x07D7);
                g.tick(16); g.push16(0x0FDE); g.pc = 0x3E84; return;
            }
            0x0FDE => {
                g.tick(16);
                g.pc = 0x216B;
                return;
            }
            0x0FE1 => {
                g.tick(12); g.a = g.read8(0xD735);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x0FE7;
                if g.should_yield() { return; }
                continue;
            }
            0x0FE7 => {
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x48DF);
                g.tick(16); g.push16(0x0FEF); g.pc = 0x3E84; return;
            }
            0x0FEF => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0FF0 => {
                g.tick(12); g.a = g.read8(0xD735);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x0FF6;
                if g.should_yield() { return; }
                continue;
            }
            0x0FF6 => {
                g.tick(8); g.b = 0x11;
                g.tick(12); g.set_hl(0x5077);
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x0FFE => {
                g.tick(12); g.set_hl(0x4F0C);
                g.tick(8); g.b = 0x3F;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x1006 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD4E0, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x1010); g.pc = 0x1050; return;
            }
            0x1010 => {
                g.tick(16); g.push16(0x1013); g.pc = 0x1060; return;
            }
            0x1013 => {
                g.tick(12); g.set_hl(0xD4E3);
                g.tick(12); g.set_bc(0x0020);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x101D); g.pc = 0x166E; return;
            }
            0x101D => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xD4E0);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x1025;
                if g.should_yield() { return; }
                continue;
            }
            0x1025 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.c = 0x00;
                g.tick(12); g.set_de(0xC110);
                g.pc = 0x102B;
                if g.should_yield() { return; }
            }
            0x102B => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF8E, g.a);
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x1044); g.pc = 0x106F; return;
            }
            0x1044 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.alu_add(0x0A);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x102B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x104F;
                if g.should_yield() { return; }
                continue;
            }
            0x104F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1050 => {
                g.tick(12); g.set_hl(0xC110);
                g.tick(12); g.set_de(0xC210);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.b = 0xE0;
                g.pc = 0x1059;
                if g.should_yield() { return; }
            }
            0x1059 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1059;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x105F;
                if g.should_yield() { return; }
                continue;
            }
            0x105F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1060 => {
                g.tick(12); g.set_hl(0xC112);
                g.tick(12); g.set_de(0x0010);
                g.tick(8); g.c = 0x0E;
                g.pc = 0x1068;
                if g.should_yield() { return; }
            }
            0x1068 => {
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1068;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x106E;
                if g.should_yield() { return; }
                continue;
            }
            0x106E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x106F => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xD4E3);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.a = g.read8(0xFF8D);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFF8E);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = g.read8(0xFF8E);
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(8); g.alu_and(0x3F);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.a = g.read8(0xFF8D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1098;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x108A;
                if g.should_yield() { return; }
                continue;
            }
            0x108A => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x10AB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x108E;
                if g.should_yield() { return; }
                continue;
            }
            0x108E => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD503);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1098 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF8E, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD503);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.a = g.read8(0xFF8D);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFF8E);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x10AB => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD503);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.a = g.read8(0xFF8D);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x10BA => {
                g.tick(16); g.push16(0x10BD); g.pc = 0x1E64; return;
            }
            0x10BD => {
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x10C1); g.pc = 0x381E; return;
            }
            0x10C1 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(8); g.alu_cp(0x46);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x10D3;
                    return;
                }
                g.tick(8);
                g.pc = 0x10C8;
                if g.should_yield() { return; }
                continue;
            }
            0x10C8 => {
                g.tick(8); g.a = g.read8(0xFFB5);
                g.tick(8); g.alu_and(0x09);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x10D3;
                    return;
                }
                g.tick(8);
                g.pc = 0x10CE;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_10ce(g: &mut Gb) {
    loop {
        match g.pc {
            0x10CE => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x10BA;
                    return;
                }
                g.tick(8);
                g.pc = 0x10D1;
                if g.should_yield() { return; }
                continue;
            }
            0x10D1 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x10D3 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x10D5 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCF12);
                g.tick(8); g.write8(0xFFB8, g.a);
                g.tick(12); g.write8(0x2000, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_bc(0x0004);
                g.tick(12); g.set_de(0xD35E);
                g.tick(16); g.push16(0x10F1); g.pc = 0x00B1; return;
            }
            0x10F1 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFB8, g.a);
                g.tick(12); g.write8(0x2000, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x10F8 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.a = 0x71;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x62;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = 0x63;
                g.pc = 0x1103;
                if g.should_yield() { return; }
            }
            0x1103 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1103;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1107;
                if g.should_yield() { return; }
                continue;
            }
            0x1107 => {
                g.tick(12); g.a = g.read8(0xCF93);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.a = 0x6D;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1110;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x110F;
                if g.should_yield() { return; }
                continue;
            }
            0x110E => {
                g.tick(12); g.set_bc(0x773D);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.pc = 0x1113;
                if g.should_yield() { return; }
            }
            0x110F => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.pc = 0x1110;
                if g.should_yield() { return; }
            }
            0x1110 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.pc = 0x1113;
                if g.should_yield() { return; }
            }
            0x1113 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x111C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1116;
                if g.should_yield() { return; }
                continue;
            }
            0x1116 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x112F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x111A;
                if g.should_yield() { return; }
                continue;
            }
            0x111A => {
                g.tick(8); g.e = 0x01;
                g.pc = 0x111C;
                if g.should_yield() { return; }
            }
            0x111C => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.alu_sub(0x08);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x112B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1121;
                if g.should_yield() { return; }
                continue;
            }
            0x1121 => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.a = 0x6B;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x112F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1129;
                if g.should_yield() { return; }
                continue;
            }
            0x1129 => {
                g.tick(12);
                g.pc = 0x111C;
                if g.should_yield() { return; }
                continue;
            }
            0x112B => {
                g.tick(8); g.a = 0x63;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x112F;
                if g.should_yield() { return; }
            }
            0x112F => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1132 => {
                g.tick(12); g.set_hl(0x442B);
                g.tick(8); g.b = 0x01;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x1144 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD0A9, g.a);
                g.pc = 0x1149;
                if g.should_yield() { return; }
            }
            0x1149 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.a = 0x3A;
                g.tick(16); g.push16(0x1159); g.pc = 0x3EB4; return;
            }
            0x1159 => {
                g.tick(12); g.set_hl(0xD11D);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1167;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1163;
                if g.should_yield() { return; }
                continue;
            }
            0x1163 => {
                g.tick(8); g.alu_cp(0x98);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x116D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1167;
                if g.should_yield() { return; }
                continue;
            }
            0x1167 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x116D => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_de(0x9000);
                g.tick(16); g.push16(0x1174); g.pc = 0x143E; return;
            }
            0x1174 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x3D;
                g.tick(16); g.push16(0x117D); g.pc = 0x3E7E; return;
            }
            0x117D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFE1, g.a);
                g.tick(16); g.push16(0x1183); g.pc = 0x6203; return;
            }
            0x1183 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD0A9, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16);
                g.pc = 0x3E7E;
                return;
            }
            0x118B => {
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD082);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD082, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x1199); g.pc = 0x11A5; return;
            }
            0x1199 => {
                g.tick(16); g.push16(0x119C); g.pc = 0x2238; return;
            }
            0x119C => {
                g.tick(16); g.push16(0x119F); g.pc = 0x373E; return;
            }
            0x119F => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD082, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x11A5 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x5462);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.a = 0x0E;
                g.tick(16); g.push16(0x11B4); g.pc = 0x35D9; return;
            }
            0x11B4 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xC0F1, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xC0F2, g.a);
                g.tick(16); g.push16(0x11C1); g.pc = 0x35E8; return;
            }
            0x11C1 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.c = 0x14;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_11c8(g: &mut Gb) {
    loop {
        match g.pc {
            0x11C8 => {
                g.tick(8); g.a = g.read8(0xFFD7);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(16); g.push16(0x11D1); g.pc = 0x3DD8; return;
            }
            0x11D1 => {
                g.tick(16); g.push16(0x11D4); g.pc = 0x0082; return;
            }
            0x11D4 => {
                g.tick(16); g.push16(0x11D7); g.pc = 0x11EC; return;
            }
            0x11D7 => {
                g.tick(16); g.push16(0x11DA); g.pc = 0x12D1; return;
            }
            0x11DA => {
                g.tick(16);
                g.pc = 0x1226;
                if g.should_yield() { return; }
                continue;
            }
            0x11DD => {
                g.tick(8); g.a = g.read8(0xFFD7);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(16); g.push16(0x11E6); g.pc = 0x11EC; return;
            }
            0x11E6 => {
                g.tick(16); g.push16(0x11E9); g.pc = 0x12D6; return;
            }
            0x11E9 => {
                g.tick(16);
                g.pc = 0x1226;
                if g.should_yield() { return; }
                continue;
            }
            0x11EC => {
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x11F1); g.pc = 0x35D9; return;
            }
            0x11F1 => {
                g.tick(16); g.push16(0x11F4); g.pc = 0x36C3; return;
            }
            0x11F4 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(12); g.write8(0xCC37, g.a);
                g.tick(12); g.set_hl(0xCC24);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.pc = 0x1205;
                if g.should_yield() { return; }
            }
            0x1202 => {
                if g.flag_z() {
                    g.tick(16); g.push16(0x1205); g.pc = 0x223C; return;
                }
                g.tick(12);
                g.pc = 0x1205;
                if g.should_yield() { return; }
                continue;
            }
            0x1205 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x1206;
                if g.should_yield() { return; }
            }
            0x1206 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCC2B);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1214;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1213;
                if g.should_yield() { return; }
                continue;
            }
            0x1213 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.pc = 0x1214;
                if g.should_yield() { return; }
            }
            0x1214 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD11E);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = 0x03;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1222;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x121D;
                if g.should_yield() { return; }
                continue;
            }
            0x121D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD11E, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x1222;
                if g.should_yield() { return; }
            }
            0x1222 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1226 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC4A, g.a);
                g.tick(8); g.a = 0x40;
                g.pc = 0x122D;
                if g.should_yield() { return; }
            }
            0x122A => {
                if g.flag_z() {
                    g.tick(16); g.push16(0x122D); g.pc = 0x403E; return;
                }
                g.tick(12);
                g.pc = 0x122D;
                if g.should_yield() { return; }
                continue;
            }
            0x122D => {
                g.tick(12); g.write8(0xD09A, g.a);
                g.tick(16); g.push16(0x1233); g.pc = 0x3AAF; return;
            }
            0x1233 => {
                g.tick(8); g.push16(g.af());
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD09A, g.a);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(12); g.write8(0xCC2B, g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1258;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1243;
                if g.should_yield() { return; }
                continue;
            }
            0x1243 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0x4E18);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x1251); g.pc = 0x3E84; return;
            }
            0x1251 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x1258;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1253;
                if g.should_yield() { return; }
                continue;
            }
            0x1253 => {
                g.tick(16); g.push16(0x1256); g.pc = 0x154A; return;
            }
            0x1256 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x128F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1258;
                if g.should_yield() { return; }
                continue;
            }
            0x1258 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x125C); g.pc = 0x3BD9; return;
            }
            0x125C => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xCC35);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x12A2;
                    return;
                }
                g.tick(12);
                g.pc = 0x1269;
                if g.should_yield() { return; }
                continue;
            }
            0x1269 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(8);
                let v_t = g.b; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x129D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1270;
                if g.should_yield() { return; }
                continue;
            }
            0x1270 => {
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x129D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1276;
                if g.should_yield() { return; }
                continue;
            }
            0x1276 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0xD163);
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.write8(0xCFD8, g.a);
                g.tick(16); g.push16(0x128D); g.pc = 0x35E8; return;
            }
            0x128D => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x128F => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.set_hl(0x12CC);
                g.tick(16); g.push16(0x1296); g.pc = 0x3C36; return;
            }
            0x1296 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.pc = 0x129D;
                if g.should_yield() { return; }
            }
            0x129D => {
                g.tick(16); g.push16(0x12A0); g.pc = 0x35E8; return;
            }
            0x12A0 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_12a2(g: &mut Gb) {
    loop {
        match g.pc {
            0x12A2 => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x12BB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x12A6;
                if g.should_yield() { return; }
                continue;
            }
            0x12A6 => {
                g.tick(8); g.b = 0x04;
                g.tick(12); g.set_hl(0x5E98);
                g.tick(16); g.push16(0x12AE); g.pc = 0x3E84; return;
            }
            0x12AE => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(16); g.push16(0x12B8); g.pc = 0x12D6; return;
            }
            0x12B8 => {
                g.tick(16);
                g.pc = 0x1226;
                return;
            }
            0x12BB => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(8); g.b = 0x04;
                g.tick(12); g.set_hl(0x61C5);
                g.tick(16); g.push16(0x12C9); g.pc = 0x3E84; return;
            }
            0x12C9 => {
                g.tick(16);
                g.pc = 0x1226;
                return;
            }
            0x12CC => {
                g.tick(4); g.op_rla();
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.b = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1321;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x12D1;
                if g.should_yield() { return; }
                continue;
            }
            0x12D1 => {
                g.tick(12); g.set_hl(0x5875);
                g.tick(12);
                g.pc = 0x12D9;
                if g.should_yield() { return; }
                continue;
            }
            0x12D6 => {
                g.tick(12); g.set_hl(0x5886);
                g.pc = 0x12D9;
                if g.should_yield() { return; }
            }
            0x12D9 => {
                g.tick(8); g.b = 0x04;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x12DE => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x12F3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x12E9;
                if g.should_yield() { return; }
                continue;
            }
            0x12E9 => {
                g.tick(8); g.a = 0x85;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x8D;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x93);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x12F3 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x16;
                g.tick(16); g.push16(0x12FB); g.pc = 0x3E7E; return;
            }
            0x12FB => {
                g.tick(16); g.push16(0x12FE); g.pc = 0x4E8B; return;
            }
            0x12FE => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.pc = 0x1300;
                if g.should_yield() { return; }
            }
            0x1300 => {
                g.tick(16);
                g.pc = 0x3E7E;
                return;
            }
            0x1302 => {
                g.tick(8); g.a = 0x3E;
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.c = 0x02;
                g.tick(12); g.a = g.read8(0xCFB8);
                g.tick(8); g.alu_cp(0x64);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x131B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x130F;
                if g.should_yield() { return; }
                continue;
            }
            0x1303 => {
                g.tick(8); g.a = 0x6E;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.c = 0x02;
                g.tick(12); g.a = g.read8(0xCFB8);
                g.tick(8); g.alu_cp(0x64);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x131B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x130F;
                if g.should_yield() { return; }
                continue;
            }
            0x130F => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(12);
                g.pc = 0x131B;
                if g.should_yield() { return; }
                continue;
            }
            0x1313 => {
                g.tick(8); g.a = 0x6E;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.c = 0x03;
                g.pc = 0x1318;
                if g.should_yield() { return; }
            }
            0x1318 => {
                g.tick(12); g.a = g.read8(0xCFB8);
                g.pc = 0x131B;
                if g.should_yield() { return; }
            }
            0x131B => {
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.set_de(0xD11D);
                g.pc = 0x1321;
                if g.should_yield() { return; }
            }
            0x1321 => {
                g.tick(8); g.b = 0x41;
                g.tick(16);
                g.pc = 0x3C5B;
                return;
            }
            0x132F => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x0E;
                g.tick(16); g.push16(0x1337); g.pc = 0x3E7E; return;
            }
            0x1337 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD0B4);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.set_de(0x7B92);
                g.tick(8); g.b = 0x66;
                g.tick(8); g.alu_cp(0xB6);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x137A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x134D;
                if g.should_yield() { return; }
                continue;
            }
            0x134D => {
                g.tick(12); g.set_de(0x6920);
                g.tick(8); g.alu_cp(0xB8);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x137A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1354;
                if g.should_yield() { return; }
                continue;
            }
            0x1354 => {
                g.tick(12); g.set_de(0x67A1);
                g.tick(8); g.b = 0x77;
                g.tick(8); g.alu_cp(0xB7);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x137A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x135D;
                if g.should_yield() { return; }
                continue;
            }
            0x135D => {
                g.tick(8); g.a = 0x3A;
                g.tick(16); g.push16(0x1362); g.pc = 0x3EB4; return;
            }
            0x1362 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_bc(0x001C);
                g.tick(12); g.set_hl(0x43DE);
                g.tick(16); g.push16(0x136F); g.pc = 0x3A74; return;
            }
            0x136F => {
                g.tick(12); g.set_de(0xD0B7);
                g.tick(12); g.set_bc(0x001C);
                g.tick(16); g.push16(0x1378); g.pc = 0x00B1; return;
            }
            0x1378 => {
                g.tick(12);
                g.pc = 0x1382;
                if g.should_yield() { return; }
                continue;
            }
            0x137A => {
                g.tick(12); g.set_hl(0xD0C1);
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.pc = 0x1382;
                if g.should_yield() { return; }
            }
            0x1382 => {
                g.tick(12); g.a = g.read8(0xD0B4);
                g.tick(12); g.write8(0xD0B7, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x1393); g.pc = 0x3E7E; return;
            }
            0x1393 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1394 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD2B4);
                g.pc = 0x139A;
                if g.should_yield() { return; }
            }
            0x139A => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x139F); g.pc = 0x3A6A; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_139f(g: &mut Gb) {
    loop {
        match g.pc {
            0x139F => {
                g.tick(12); g.set_de(0xCD6D);
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x13A9); g.pc = 0x00B1; return;
            }
            0x13A9 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x13AD => {
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(8);
                g.c = g.c & 0x7F;
                g.tick(8);
                g.c = g.c & 0xBF;
                g.tick(8);
                g.c = g.c & 0xDF;
                g.tick(8);
                let v_t = g.b; g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x13BF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x13B8;
                if g.should_yield() { return; }
                continue;
            }
            0x13B8 => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x13BF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x13BC;
                if g.should_yield() { return; }
                continue;
            }
            0x13BC => {
                g.tick(8); g.write8(g.hl(), 0xF0);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x13BF;
                if g.should_yield() { return; }
            }
            0x13BF => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(16); g.push16(0x13C5); g.pc = 0x13E4; return;
            }
            0x13C5 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(16); g.push16(0x13C9); g.pc = 0x13E4; return;
            }
            0x13C9 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x13BF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x13CD;
                if g.should_yield() { return; }
                continue;
            }
            0x13CD => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x13E3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x13D1;
                if g.should_yield() { return; }
                continue;
            }
            0x13D1 => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x13D6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x13D5;
                if g.should_yield() { return; }
                continue;
            }
            0x13D5 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.pc = 0x13D6;
                if g.should_yield() { return; }
            }
            0x13D6 => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x13DD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x13DA;
                if g.should_yield() { return; }
                continue;
            }
            0x13DA => {
                g.tick(8); g.write8(g.hl(), 0xF0);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x13DD;
                if g.should_yield() { return; }
            }
            0x13DD => {
                g.tick(8); g.write8(g.hl(), 0xF6);
                g.tick(16); g.push16(0x13E2); g.pc = 0x38C8; return;
            }
            0x13E2 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x13E3;
                if g.should_yield() { return; }
            }
            0x13E3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x13E4 => {
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x13FE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x13E9;
                if g.should_yield() { return; }
                continue;
            }
            0x13E9 => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x13F8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x13ED;
                if g.should_yield() { return; }
                continue;
            }
            0x13ED => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x13F6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x13F1;
                if g.should_yield() { return; }
                continue;
            }
            0x13F1 => {
                g.tick(8); g.write8(g.hl(), 0xF0);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8);
                g.b = g.b & 0xDF;
                g.pc = 0x13F6;
                if g.should_yield() { return; }
            }
            0x13F6 => {
                g.tick(8);
                g.b = g.b & 0x7F;
                g.pc = 0x13F8;
                if g.should_yield() { return; }
            }
            0x13F8 => {
                g.tick(8); g.alu_add(0xF6);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(16);
                g.pc = 0x38C8;
                return;
            }
            0x13FE => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x13F8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1402;
                if g.should_yield() { return; }
                continue;
            }
            0x1402 => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x1405;
                if g.should_yield() { return; }
                continue;
            }
            0x1405 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1407 => {
                g.tick(12); g.set_bc(0xD0B7);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD0AA, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD0AB, g.a);
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_cp(0xB6);
                g.tick(8); g.a = 0x0B;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x143B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x141D;
                if g.should_yield() { return; }
                continue;
            }
            0x141D => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_cp(0x1F);
                g.tick(8); g.a = 0x09;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x143B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1424;
                if g.should_yield() { return; }
                continue;
            }
            0x1424 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_cp(0x4A);
                g.tick(8); g.a = 0x0A;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x143B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x142B;
                if g.should_yield() { return; }
                continue;
            }
            0x142B => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_cp(0x74);
                g.tick(8); g.a = 0x0B;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x143B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1432;
                if g.should_yield() { return; }
                continue;
            }
            0x1432 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_cp(0x99);
                g.tick(8); g.a = 0x0C;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x143B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1439;
                if g.should_yield() { return; }
                continue;
            }
            0x1439 => {
                g.tick(8); g.a = 0x0D;
                g.pc = 0x143B;
                if g.should_yield() { return; }
            }
            0x143B => {
                g.tick(16);
                g.pc = 0x23F8;
                return;
            }
            0x143E => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0x000B);
                g.tick(16); g.push16(0x1445); g.pc = 0x1407; return;
            }
            0x1445 => {
                g.tick(12); g.set_hl(0xD0C1);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.pc = 0x144B;
                if g.should_yield() { return; }
            }
            0x144B => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.alu_and(0x0F);
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0x07;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.a = 0x07;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF8D);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(16); g.push16(0x147A); g.pc = 0x3E99; return;
            }
            0x147A => {
                g.tick(12); g.set_hl(0xA000);
                g.tick(16); g.push16(0x1480); g.pc = 0x14BC; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_1480(g: &mut Gb) {
    loop {
        match g.pc {
            0x1480 => {
                g.tick(12); g.set_de(0xA188);
                g.tick(12); g.set_hl(0xA000);
                g.tick(16); g.push16(0x1489); g.pc = 0x149F; return;
            }
            0x1489 => {
                g.tick(12); g.set_hl(0xA188);
                g.tick(16); g.push16(0x148F); g.pc = 0x14BC; return;
            }
            0x148F => {
                g.tick(12); g.set_de(0xA310);
                g.tick(12); g.set_hl(0xA188);
                g.tick(16); g.push16(0x1498); g.pc = 0x149F; return;
            }
            0x1498 => {
                g.tick(16); g.push16(0x149B); g.pc = 0x3EA9; return;
            }
            0x149B => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(16);
                g.pc = 0x14C7;
                if g.should_yield() { return; }
                continue;
            }
            0x149F => {
                g.tick(8); g.a = g.read8(0xFF8D);
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.a = g.read8(0xFF8B);
                g.pc = 0x14A7;
                if g.should_yield() { return; }
            }
            0x14A7 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x14AC;
                if g.should_yield() { return; }
            }
            0x14AC => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x14AC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x14B2;
                if g.should_yield() { return; }
                continue;
            }
            0x14B2 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0038);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x14A7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x14BB;
                if g.should_yield() { return; }
                continue;
            }
            0x14BB => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x14BC => {
                g.tick(12); g.set_bc(0x0188);
                g.pc = 0x14BF;
                if g.should_yield() { return; }
            }
            0x14BF => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x14BF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x14C6;
                if g.should_yield() { return; }
                continue;
            }
            0x14C6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x14C7 => {
                g.tick(8); g.a = 0x00;
                g.tick(16); g.push16(0x14CC); g.pc = 0x3E99; return;
            }
            0x14CC => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0xA497);
                g.tick(12); g.set_de(0xA30F);
                g.tick(12); g.set_bc(0xA187);
                g.tick(8); g.a = 0xC4;
                g.tick(8); g.write8(0xFF8B, g.a);
                g.pc = 0x14DA;
                if g.should_yield() { return; }
            }
            0x14DA => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF8B, g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x14DA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x14ED;
                if g.should_yield() { return; }
                continue;
            }
            0x14ED => {
                g.tick(12); g.a = g.read8(0xD0A9);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1501;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x14F3;
                if g.should_yield() { return; }
                continue;
            }
            0x14F3 => {
                g.tick(12); g.set_bc(0x0310);
                g.tick(12); g.set_hl(0xA188);
                g.pc = 0x14F9;
                if g.should_yield() { return; }
            }
            0x14F9 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); let v_r = g.cb_swap(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x14F9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1501;
                if g.should_yield() { return; }
                continue;
            }
            0x1501 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0xA188);
                g.tick(8); g.c = 0x31;
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16); g.push16(0x150D); g.pc = 0x15FE; return;
            }
            0x150D => {
                g.tick(16);
                g.pc = 0x3EA9;
                return;
            }
            0x1510 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD42F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC1F2);
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x151D => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD42F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1525 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD42F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xF7; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x152D => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD42F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC1F2);
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x153A => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD42F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1542 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD42F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x154A => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD42F);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(1, v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1552 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF93, g.a);
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x3F;
                g.tick(16); g.push16(0x1560); g.pc = 0x3E7E; return;
            }
            0x1560 => {
                g.tick(16); g.push16(0x1563); g.pc = 0x46D5; return;
            }
            0x1563 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x1567); g.pc = 0x3E7E; return;
            }
            0x1567 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1568 => {
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x156B;
                if g.should_yield() { return; }
            }
            0x156B => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1578;
                    return;
                }
                g.tick(8);
                g.pc = 0x1571;
                if g.should_yield() { return; }
                continue;
            }
            0x1571 => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x156B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1574;
                if g.should_yield() { return; }
                continue;
            }
            0x1574 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

