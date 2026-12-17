// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x3D (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_3d_4000(g: &mut Gb) {
    loop {
        match g.pc {
            0x4000 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4044;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4006;
                if g.should_yield() { return; }
                continue;
            }
            0x4006 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x90);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4011;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x400D;
                if g.should_yield() { return; }
                continue;
            }
            0x400D => {
                g.tick(8); g.alu_cp(0x95);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4064;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4011;
                if g.should_yield() { return; }
                continue;
            }
            0x4011 => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4030;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4018;
                if g.should_yield() { return; }
                continue;
            }
            0x4018 => {
                g.tick(12); g.set_hl(0x50D0);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x4020); g.pc = 0x3E84; return;
            }
            0x4020 => {
                g.tick(8); g.e = 0x24;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4026;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4024;
                if g.should_yield() { return; }
                continue;
            }
            0x4024 => {
                g.tick(8); g.e = 0x0A;
                g.pc = 0x4026;
                if g.should_yield() { return; }
            }
            0x4026 => {
                g.tick(12); g.set_hl(0x4000);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x402E); g.pc = 0x3E84; return;
            }
            0x402E => {
                g.tick(12);
                g.pc = 0x4036;
                if g.should_yield() { return; }
                continue;
            }
            0x4030 => {
                g.tick(12); g.a = g.read8(0xCFD7);
                g.tick(16); g.push16(0x4036); g.pc = 0x118B; return;
            }
            0x4036 => {
                g.tick(12); g.set_hl(0x40C7);
                g.tick(12); g.a = g.read8(0xD05E);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4042;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x403F;
                if g.should_yield() { return; }
                continue;
            }
            0x403F => {
                g.tick(12); g.set_hl(0x40CC);
                g.pc = 0x4042;
                if g.should_yield() { return; }
            }
            0x4042 => {
                g.tick(12);
                g.pc = 0x404F;
                if g.should_yield() { return; }
                continue;
            }
            0x4044 => {
                g.tick(16); g.push16(0x4047); g.pc = 0x40B5; return;
            }
            0x4047 => {
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x404C); g.pc = 0x372F; return;
            }
            0x404C => {
                g.tick(12); g.set_hl(0x40D6);
                g.pc = 0x404F;
                if g.should_yield() { return; }
            }
            0x404F => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x405F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4055;
                if g.should_yield() { return; }
                continue;
            }
            0x4055 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x68DF);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x405E); g.pc = 0x3E84; return;
            }
            0x405E => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x405F;
                if g.should_yield() { return; }
            }
            0x405F => {
                g.tick(16); g.push16(0x4062); g.pc = 0x3C36; return;
            }
            0x4062 => {
                g.tick(12);
                g.pc = 0x40C6;
                return;
            }
            0x4064 => {
                g.tick(8); g.b = 0x48;
                g.tick(16); g.push16(0x4069); g.pc = 0x3422; return;
            }
            0x4069 => {
                g.tick(12); g.a = g.read8(0xCFD7);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(8); g.alu_cp(0x91);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x408F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4073;
                if g.should_yield() { return; }
                continue;
            }
            0x4073 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4081;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4077;
                if g.should_yield() { return; }
                continue;
            }
            0x4077 => {
                g.tick(12); g.set_hl(0x6C87);
                g.tick(8); g.b = 0x0F;
                g.tick(16); g.push16(0x407F); g.pc = 0x3E84; return;
            }
            0x407F => {
                g.tick(12);
                g.pc = 0x4011;
                if g.should_yield() { return; }
                continue;
            }
            0x4081 => {
                g.tick(12); g.set_hl(0x40D1);
                g.tick(16); g.push16(0x4087); g.pc = 0x3C36; return;
            }
            0x4087 => {
                g.tick(12); g.set_hl(0x40E0);
                g.tick(16); g.push16(0x408D); g.pc = 0x3C36; return;
            }
            0x408D => {
                g.tick(12);
                g.pc = 0x40C6;
                return;
            }
            0x408F => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4081;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4093;
                if g.should_yield() { return; }
                continue;
            }
            0x4093 => {
                g.tick(12); g.set_hl(0x40D1);
                g.tick(16); g.push16(0x4099); g.pc = 0x3C36; return;
            }
            0x4099 => {
                g.tick(12); g.set_hl(0x40DB);
                g.tick(16); g.push16(0x409F); g.pc = 0x3C36; return;
            }
            0x409F => {
                g.tick(12); g.set_hl(0x6C87);
                g.tick(8); g.b = 0x0F;
                g.tick(16); g.push16(0x40A7); g.pc = 0x3E84; return;
            }
            0x40A7 => {
                g.tick(12); g.set_hl(0x492B);
                g.tick(8); g.b = 0x1C;
                g.tick(16); g.push16(0x40AF); g.pc = 0x3E84; return;
            }
            0x40AF => {
                g.tick(12); g.set_hl(0x40C7);
                g.tick(16); g.push16(0x40B5); g.pc = 0x3C36; return;
            }
            0x40B5 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC0F1, g.a);
                g.tick(8); g.a = 0x80;
                g.tick(12); g.write8(0xC0F2, g.a);
                g.tick(8); g.a = 0xE9;
                g.tick(16); g.push16(0x40C3); g.pc = 0x2238; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3d_40c3(g: &mut Gb) {
    loop {
        match g.pc {
            0x40C3 => {
                g.tick(16);
                g.pc = 0x373E;
                return;
            }
            0x40C6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x40CC => {
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); g.op_rla();
                g.tick(4);
                g.tick(4);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4126;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40D6;
                if g.should_yield() { return; }
                continue;
            }
            0x40D6 => {
                g.tick(4); g.op_rla();
                g.tick(4); g.op_rrca();
                g.tick(4);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x412B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40DB;
                if g.should_yield() { return; }
                continue;
            }
            0x40DB => {
                g.tick(4); g.op_rla();
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4130;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40E0;
                if g.should_yield() { return; }
                continue;
            }
            0x40E0 => {
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4135;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40E5;
                if g.should_yield() { return; }
                continue;
            }
            0x40E5 => {
                g.tick(12); g.set_hl(0xCFE5);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(12); g.set_hl(0x413A);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4137;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40EF;
                if g.should_yield() { return; }
                continue;
            }
            0x40EF => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(12); g.set_hl(0xCFE5);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCCE3, g.a);
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCCE4, g.a);
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(8); g.a = 0x19;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x4108); g.pc = 0x38A5; return;
            }
            0x4108 => {
                g.tick(12); g.set_hl(0xCFF3);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.b = 0x04;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x411D); g.pc = 0x38B2; return;
            }
            0x411D => {
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(12); g.set_hl(0x413A);
                g.tick(8); g.alu_cp(0x46);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4137;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4126;
                if g.should_yield() { return; }
                continue;
            }
            0x4126 => {
                g.tick(12); g.set_hl(0x4141);
                g.tick(8); g.alu_cp(0x28);
                g.pc = 0x412B;
                if g.should_yield() { return; }
            }
            0x412B => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4137;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x412D;
                if g.should_yield() { return; }
                continue;
            }
            0x412D => {
                g.tick(12); g.set_hl(0x4148);
                g.pc = 0x4130;
                if g.should_yield() { return; }
            }
            0x4130 => {
                g.tick(8); g.alu_cp(0x0A);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4137;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4134;
                if g.should_yield() { return; }
                continue;
            }
            0x4134 => {
                g.tick(12); g.set_hl(0x414F);
                g.pc = 0x4137;
                if g.should_yield() { return; }
            }
            0x4135 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.pc = 0x4137;
                if g.should_yield() { return; }
            }
            0x4137 => {
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x413F => {
                g.tick(12);
                g.pc = 0x4154;
                if g.should_yield() { return; }
                continue;
            }
            0x4146 => {
                g.tick(12);
                g.pc = 0x4154;
                if g.should_yield() { return; }
                continue;
            }
            0x414D => {
                g.tick(12);
                g.pc = 0x4154;
                if g.should_yield() { return; }
                continue;
            }
            0x4154 => {
                g.tick(12); g.set_hl(0x4158);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x415D => {
                g.tick(12); g.set_hl(0x4163);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x4168 => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xCFE6);
                g.tick(12); g.set_de(0xCCE4);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(8); g.a = 0x19;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x4183); g.pc = 0x38A5; return;
            }
            0x4183 => {
                g.tick(12); g.set_hl(0xCFF3);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.b = 0x04;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x4198); g.pc = 0x38B2; return;
            }
            0x4198 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(12); g.set_hl(0x41B1);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x41A1;
                if g.should_yield() { return; }
                continue;
            }
            0x41A1 => {
                g.tick(12); g.set_hl(0x41CA);
                g.tick(8); g.alu_cp(0x1E);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x41A7;
                if g.should_yield() { return; }
                continue;
            }
            0x41A7 => {
                g.tick(12); g.set_hl(0x41B8);
                g.tick(8); g.alu_cp(0x46);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x41AD;
                if g.should_yield() { return; }
                continue;
            }
            0x41AD => {
                g.tick(12); g.set_hl(0x41BF);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x41C4 => {
                g.tick(12);
                g.pc = 0x41C6;
                if g.should_yield() { return; }
                continue;
            }
            0x41C6 => {
                g.tick(12); g.set_hl(0x41CA);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x41CF => {
                g.tick(16); g.push16(0x41D2); g.pc = 0x36A3; return;
            }
            0x41D2 => {
                g.tick(12); g.set_hl(0xC3F3);
                g.tick(12); g.set_bc(0x070C);
                g.tick(16); g.push16(0x41DB); g.pc = 0x16F0; return;
            }
            0x41DB => {
                g.tick(12); g.set_hl(0xC408);
                g.tick(12); g.set_de(0xD157);
                g.tick(16); g.push16(0x41E4); g.pc = 0x1723; return;
            }
            0x41E4 => {
                g.tick(12); g.set_hl(0xC46C);
                g.tick(12); g.set_de(0xD886);
                g.tick(16); g.push16(0x41ED); g.pc = 0x1723; return;
            }
            0x41ED => {
                g.tick(12); g.set_hl(0xC449);
                g.tick(8); g.a = 0x69;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x6A);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(12); g.set_hl(0x69E9);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x4201); g.pc = 0x3E84; return;
            }
            0x4201 => {
                g.tick(8); g.c = 0x96;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3d_4206(g: &mut Gb) {
    loop {
        match g.pc {
            0x4206 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.a = g.read8(0xD05F);
                g.tick(12); g.set_hl(0xD025);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4217;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4211;
                if g.should_yield() { return; }
                continue;
            }
            0x4211 => {
                g.tick(12); g.a = g.read8(0xD064);
                g.tick(12); g.set_hl(0xCFF6);
                g.pc = 0x4217;
                if g.should_yield() { return; }
            }
            0x4217 => {
                g.tick(8); g.c = 0x04;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x421A;
                if g.should_yield() { return; }
            }
            0x421A => {
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                if g.flag_c() {
                    g.tick(16); g.push16(0x421F); g.pc = 0x4225; return;
                }
                g.tick(12);
                g.pc = 0x421F;
                if g.should_yield() { return; }
                continue;
            }
            0x421F => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4223;
                if g.should_yield() { return; }
                continue;
            }
            0x4223 => {
                g.tick(12);
                g.pc = 0x421A;
                if g.should_yield() { return; }
                continue;
            }
            0x4225 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_rl(g.a); g.a = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x422D => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.a = g.read8(0xD060);
                g.tick(12); g.set_hl(0xD024);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x423E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4238;
                if g.should_yield() { return; }
                continue;
            }
            0x4238 => {
                g.tick(12); g.a = g.read8(0xD065);
                g.tick(12); g.set_hl(0xCFF5);
                g.pc = 0x423E;
                if g.should_yield() { return; }
            }
            0x423E => {
                g.tick(8); g.c = 0x04;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x4241;
                if g.should_yield() { return; }
            }
            0x4241 => {
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                if g.flag_c() {
                    g.tick(16); g.push16(0x4246); g.pc = 0x424C; return;
                }
                g.tick(12);
                g.pc = 0x4246;
                if g.should_yield() { return; }
                continue;
            }
            0x4246 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x424A;
                if g.should_yield() { return; }
                continue;
            }
            0x424A => {
                g.tick(12);
                g.pc = 0x4241;
                if g.should_yield() { return; }
                continue;
            }
            0x424C => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8);
                let v_t = g.read8(g.hl()); let v_r = g.cb_rr(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4257;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4255;
                if g.should_yield() { return; }
                continue;
            }
            0x4255 => {
                g.tick(8); g.write8(g.hl(), 0x01);
                g.pc = 0x4257;
                if g.should_yield() { return; }
            }
            0x4257 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4259 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFD7, g.a);
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x4262); g.pc = 0x3E05; return;
            }
            0x4262 => {
                g.tick(12); g.set_hl(0x615A);
                g.tick(8); g.b = 0x3D;
                g.tick(16); g.push16(0x426A); g.pc = 0x3E84; return;
            }
            0x426A => {
                g.tick(12); g.set_hl(0xC3B3);
                g.tick(8); g.c = 0x00;
                g.pc = 0x426F;
                if g.should_yield() { return; }
            }
            0x426F => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x07);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4274;
                if g.should_yield() { return; }
                continue;
            }
            0x4274 => {
                g.tick(8); g.d = 0x00;
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.pc = 0x4278;
                if g.should_yield() { return; }
            }
            0x4278 => {
                g.tick(16); g.push16(0x427B); g.pc = 0x428D; return;
            }
            0x427B => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.a = 0x07;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4278;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4283;
                if g.should_yield() { return; }
                continue;
            }
            0x4283 => {
                g.tick(8); g.c = 0x04;
                g.tick(16); g.push16(0x4288); g.pc = 0x372F; return;
            }
            0x4288 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(12);
                g.pc = 0x426F;
                if g.should_yield() { return; }
                continue;
            }
            0x428D => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.e = 0x07;
                g.pc = 0x4292;
                if g.should_yield() { return; }
            }
            0x4292 => {
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(12); g.set_bc(0x0014);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4292;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x429B;
                if g.should_yield() { return; }
                continue;
            }
            0x429B => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x429F => {
                g.tick(12); g.set_hl(0xC404);
                g.tick(8); g.c = 0x00;
                g.pc = 0x42A4;
                if g.should_yield() { return; }
            }
            0x42A4 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x09);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x42A9;
                if g.should_yield() { return; }
                continue;
            }
            0x42A9 => {
                g.tick(8); g.d = 0x5B;
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.pc = 0x42AD;
                if g.should_yield() { return; }
            }
            0x42AD => {
                g.tick(16); g.push16(0x42B0); g.pc = 0x42C2; return;
            }
            0x42B0 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_sub(0x07);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42AD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42B8;
                if g.should_yield() { return; }
                continue;
            }
            0x42B8 => {
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x42BD); g.pc = 0x372F; return;
            }
            0x42BD => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x42A4;
                if g.should_yield() { return; }
                continue;
            }
            0x42C2 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.e = 0x07;
                g.pc = 0x42C7;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3d_42c7(g: &mut Gb) {
    loop {
        match g.pc {
            0x42C7 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_cp(0x31);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x42CE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42CC;
                if g.should_yield() { return; }
                continue;
            }
            0x42CC => {
                g.tick(8); g.a = 0x7F;
                g.pc = 0x42CE;
                if g.should_yield() { return; }
            }
            0x42CE => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_bc(0x0014);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42C7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42D7;
                if g.should_yield() { return; }
                continue;
            }
            0x42D7 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x42DB => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0xA5);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x42DF;
                if g.should_yield() { return; }
                continue;
            }
            0x42DF => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_and(0x07);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x42E6;
                if g.should_yield() { return; }
                continue;
            }
            0x42E6 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x42E9;
                if g.should_yield() { return; }
                continue;
            }
            0x42E9 => {
                g.tick(12); g.set_hl(0xD02C);
                g.pc = 0x42EC;
                if g.should_yield() { return; }
            }
            0x42EA => {
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x42EC;
                if g.should_yield() { return; }
                continue;
            }
            0x42EC => {
                g.tick(16); g.push16(0x42EF); g.pc = 0x4301; return;
            }
            0x42EF => {
                g.tick(12); g.a = g.read8(0xD063);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x42F5;
                if g.should_yield() { return; }
                continue;
            }
            0x42F5 => {
                g.tick(12); g.set_hl(0xD187);
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x4301); g.pc = 0x3A74; return;
            }
            0x4301 => {
                g.tick(12); g.a = g.read8(0xCC2E);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x430A => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4320;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x430F;
                if g.should_yield() { return; }
                continue;
            }
            0x430F => {
                g.tick(8); g.alu_cp(0x06);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4320;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4313;
                if g.should_yield() { return; }
                continue;
            }
            0x4313 => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0x4E18);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x431C); g.pc = 0x3E84; return;
            }
            0x431C => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x431E;
                if g.should_yield() { return; }
                continue;
            }
            0x431E => {
                g.tick(12);
                g.pc = 0x432B;
                if g.should_yield() { return; }
                continue;
            }
            0x4320 => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0x4DB8);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x4329); g.pc = 0x3E84; return;
            }
            0x4329 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x432B;
                if g.should_yield() { return; }
                continue;
            }
            0x432B => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.e = 0x00;
                g.tick(12); g.a = g.read8(0xD46F);
                g.tick(8); g.alu_cp(0x64);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x433B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4335;
                if g.should_yield() { return; }
                continue;
            }
            0x4335 => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(8); g.alu_cp(0xC8);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x433B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x433A;
                if g.should_yield() { return; }
                continue;
            }
            0x433A => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.pc = 0x433B;
                if g.should_yield() { return; }
            }
            0x433B => {
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x4385);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x64);
                g.tick(12); g.a = g.read8(0xD46F);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4357;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4350;
                if g.should_yield() { return; }
                continue;
            }
            0x4350 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x435B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4353;
                if g.should_yield() { return; }
                continue;
            }
            0x4353 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12);
                g.pc = 0x435B;
                if g.should_yield() { return; }
                continue;
            }
            0x4357 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x435B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x435A;
                if g.should_yield() { return; }
                continue;
            }
            0x435A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x435B;
                if g.should_yield() { return; }
            }
            0x435B => {
                g.tick(12); g.write8(0xD46F, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(12); g.set_hl(0x43A6);
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_cp(0x80);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4384;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x436D;
                if g.should_yield() { return; }
                continue;
            }
            0x436D => {
                g.tick(12); g.a = g.read8(0xD470);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x437D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4372;
                if g.should_yield() { return; }
                continue;
            }
            0x4372 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4384;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4375;
                if g.should_yield() { return; }
                continue;
            }
            0x4375 => {
                g.tick(12); g.a = g.read8(0xD49B);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4384;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x437B;
                if g.should_yield() { return; }
                continue;
            }
            0x437B => {
                g.tick(12);
                g.pc = 0x4380;
                if g.should_yield() { return; }
                continue;
            }
            0x437D => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4384;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4380;
                if g.should_yield() { return; }
                continue;
            }
            0x4380 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xD470, g.a);
                g.pc = 0x4384;
                if g.should_yield() { return; }
            }
            0x4384 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3d_453f(g: &mut Gb) {
    loop {
        match g.pc {
            0x453F => {
                g.tick(12); g.set_hl(0x46FB);
                g.tick(12); g.set_de(0x9000);
                g.tick(12); g.set_bc(0x0730);
                g.tick(8); g.a = 0x3D;
                g.tick(16); g.push16(0x454D); g.pc = 0x009D; return;
            }
            0x454D => {
                g.tick(12); g.set_hl(0x4E2B);
                g.tick(12); g.set_de(0x8FD0);
                g.tick(12); g.set_bc(0x0030);
                g.tick(8); g.a = 0x3D;
                g.tick(16); g.push16(0x455B); g.pc = 0x009D; return;
            }
            0x455B => {
                g.tick(12); g.set_hl(0x4E5B);
                g.tick(12); g.set_de(0x8800);
                g.tick(12); g.set_bc(0x0400);
                g.tick(8); g.a = 0x3D;
                g.tick(16); g.push16(0x4569); g.pc = 0x009D; return;
            }
            0x4569 => {
                g.tick(12); g.set_hl(0x525B);
                g.tick(12); g.set_de(0x8F00);
                g.tick(12); g.set_bc(0x00C0);
                g.tick(8); g.a = 0x3D;
                g.tick(16); g.push16(0x4577); g.pc = 0x009D; return;
            }
            0x4577 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4578 => {
                g.tick(12); g.set_hl(0xC3B6);
                g.tick(12); g.set_de(0x45F9);
                g.tick(12); g.set_bc(0x0710);
                g.tick(16); g.push16(0x4584); g.pc = 0x45E7; return;
            }
            0x4584 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4585 => {
                g.tick(12); g.set_hl(0xC3F6);
                g.tick(12); g.set_de(0x4673);
                g.tick(12); g.set_bc(0x0407);
                g.tick(16); g.push16(0x4591); g.pc = 0x45E7; return;
            }
            0x4591 => {
                g.tick(12); g.set_hl(0xC449);
                g.tick(8); g.write8(g.hl(), 0x64);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x65);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x459A => {
                g.tick(12); g.set_hl(0xC444);
                g.tick(12); g.set_de(0x468F);
                g.tick(12); g.set_bc(0x090C);
                g.tick(16); g.push16(0x45A6); g.pc = 0x45E7; return;
            }
            0x45A6 => {
                g.tick(12); g.set_hl(0xC478);
                g.tick(8); g.write8(g.hl(), 0x96);
                g.tick(12); g.set_hl(0xC48C);
                g.tick(8); g.write8(g.hl(), 0x9D);
                g.tick(12); g.set_hl(0xC4A0);
                g.tick(8); g.write8(g.hl(), 0xA7);
                g.tick(12); g.set_hl(0xC4B4);
                g.tick(8); g.write8(g.hl(), 0xB1);
                g.tick(12); g.set_hl(0x45C7);
                g.tick(12); g.set_de(0xC300);
                g.tick(12); g.set_bc(0x0020);
                g.tick(16); g.push16(0x45C6); g.pc = 0x00B1; return;
            }
            0x45C6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x45E7 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.pc = 0x45E9;
                if g.should_yield() { return; }
            }
            0x45E9 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45E9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x45EF;
                if g.should_yield() { return; }
                continue;
            }
            0x45EF => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0014);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45E7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x45F8;
                if g.should_yield() { return; }
                continue;
            }
            0x45F8 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E18 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4E19;
                if g.should_yield() { return; }
                continue;
            }
            0x4E19 => {
                g.tick(4);
                g.tick(8); g.a = g.read8(0xFF02);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rrca();
                g.tick(8); g.e = 0x0D;
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(12);
                g.pc = 0x4EA5;
                if g.should_yield() { return; }
                continue;
            }
            0x4EA5 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(12); g.set_bc(0x1F01);
                g.tick(4); g.op_rra();
                g.tick(8); g.push16(0x4EB8); g.pc = 0x0038; return;
            }
            0x50D0 => {
                g.tick(8); g.b = 0xFE;
                g.tick(8); g.b = 0xFF;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.push16(0x50D6); g.pc = 0x0038; return;
            }
            0x50D6 => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.push16(0x50D8); g.pc = 0x0038; return;
            }
            0x50D8 => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.push16(0x50DA); g.pc = 0x0038; return;
            }
            0x50DA => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(8); g.write8(g.hl(), 0x36);
                g.tick(4);
                g.tick(4);
                g.tick(8); g.push16(0x50E6); g.pc = 0x0038; return;
            }
            0x50E6 => {
                g.tick(16); g.push16(0x50E9); g.pc = 0x80FF; return;
            }
            0x50E9 => {
                g.tick(8); g.push16(0x50EA); g.pc = 0x0038; return;
            }
            0x50EA => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x50EB;
                if g.should_yield() { return; }
                continue;
            }
            0x50EB => {
                g.tick(4); g.op_rra();
                g.tick(12);
                g.pc = 0x510D;
                return;
            }
            0x531B => {
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x5320); g.pc = 0x372F; return;
            }
            0x5320 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCEE9, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD498, g.a);
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x0405);
                g.tick(16); g.push16(0x5332); g.pc = 0x16F0; return;
            }
            0x5332 => {
                g.tick(12); g.set_de(0x5791);
                g.tick(12); g.set_hl(0xC3C9);
                g.tick(16); g.push16(0x533B); g.pc = 0x1723; return;
            }
            0x533B => {
                g.tick(12); g.set_hl(0xC3A8);
                g.tick(12); g.set_bc(0x080A);
                g.tick(16); g.push16(0x5344); g.pc = 0x16F0; return;
            }
            0x5344 => {
                g.tick(12); g.set_hl(0xC3D2);
                g.tick(12); g.set_de(0x579C);
                g.tick(16); g.push16(0x534D); g.pc = 0x1723; return;
            }
            0x534D => {
                g.tick(12); g.set_hl(0xC468);
                g.tick(12); g.set_bc(0x0612);
                g.tick(16); g.push16(0x5356); g.pc = 0x16F0; return;
            }
            0x5356 => {
                g.tick(16); g.push16(0x5359); g.pc = 0x231C; return;
            }
            0x5359 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD37, g.a);
                g.tick(12); g.write8(0xD72C, g.a);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.set_hl(0xCC24);
                g.tick(8); g.a = 0x02;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x09;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.a = 0x03;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x03;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x5377;
                if g.should_yield() { return; }
            }
            0x5377 => {
                g.tick(16); g.push16(0x537A); g.pc = 0x56BD; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3d_537a(g: &mut Gb) {
    loop {
        match g.pc {
            0x537A => {
                g.tick(16); g.push16(0x537D); g.pc = 0x3AAB; return;
            }
            0x537D => {
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5390;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5389;
                if g.should_yield() { return; }
                continue;
            }
            0x5389 => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5390;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x538D;
                if g.should_yield() { return; }
                continue;
            }
            0x538D => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.b = 0x08;
                g.pc = 0x5390;
                if g.should_yield() { return; }
            }
            0x5390 => {
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.alu_add(0xC0);
                g.tick(12); g.write8(0xCC42, g.a);
                g.tick(12); g.write8(0xCC43, g.a);
                g.pc = 0x5399;
                if g.should_yield() { return; }
            }
            0x5399 => {
                g.tick(12); g.set_hl(0xCC42);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFFAC, g.a);
                g.tick(16); g.push16(0x53A2); g.pc = 0x1FF6; return;
            }
            0x53A2 => {
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_hl(0xCC42);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFFAC, g.a);
                g.tick(16); g.push16(0x53AC); g.pc = 0x1FF6; return;
            }
            0x53AC => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5399;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53B0;
                if g.should_yield() { return; }
                continue;
            }
            0x53B0 => {
                g.tick(8); g.alu_and(0xF0);
                g.tick(8); g.alu_cp(0xC0);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5399;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53B6;
                if g.should_yield() { return; }
                continue;
            }
            0x53B6 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_and(0x0C);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53C4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53BB;
                if g.should_yield() { return; }
                continue;
            }
            0x53BB => {
                g.tick(12); g.a = g.read8(0xCC42);
                g.tick(8); g.alu_and(0x0C);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5377;
                    return;
                }
                g.tick(8);
                g.pc = 0x53C2;
                if g.should_yield() { return; }
                continue;
            }
            0x53C2 => {
                g.tick(12);
                g.pc = 0x53DF;
                if g.should_yield() { return; }
                continue;
            }
            0x53C4 => {
                g.tick(12); g.a = g.read8(0xCC42);
                g.tick(8); g.alu_and(0x0C);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53D1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53CB;
                if g.should_yield() { return; }
                continue;
            }
            0x53CB => {
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53DF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53D1;
                if g.should_yield() { return; }
                continue;
            }
            0x53D1 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCC42, g.a);
                g.tick(8); g.alu_and(0x03);
                g.tick(12); g.write8(0xCC26, g.a);
                g.pc = 0x53DF;
                if g.should_yield() { return; }
            }
            0x53DF => {
                g.tick(16); g.push16(0x53E2); g.pc = 0x1E64; return;
            }
            0x53E2 => {
                g.tick(16); g.push16(0x53E5); g.pc = 0x1E64; return;
            }
            0x53E5 => {
                g.tick(12); g.set_hl(0xCC42);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFFAC, g.a);
                g.tick(16); g.push16(0x53EE); g.pc = 0x1FF6; return;
            }
            0x53EE => {
                g.tick(16); g.push16(0x53F1); g.pc = 0x1FF6; return;
            }
            0x53F1 => {
                g.tick(8); g.b = 0x14;
                g.pc = 0x53F3;
                if g.should_yield() { return; }
            }
            0x53F3 => {
                g.tick(16); g.push16(0x53F6); g.pc = 0x1E64; return;
            }
            0x53F6 => {
                g.tick(16); g.push16(0x53F9); g.pc = 0x2149; return;
            }
            0x53F9 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53F3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53FC;
                if g.should_yield() { return; }
                continue;
            }
            0x53FC => {
                g.tick(8); g.b = 0x7F;
                g.tick(8); g.c = 0x7F;
                g.tick(8); g.d = 0x7F;
                g.tick(8); g.e = 0xEC;
                g.tick(12); g.a = g.read8(0xCC42);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x541A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x540B;
                if g.should_yield() { return; }
                continue;
            }
            0x540B => {
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x541A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5413;
                if g.should_yield() { return; }
                continue;
            }
            0x5413 => {
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x541A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5418;
                if g.should_yield() { return; }
                continue;
            }
            0x5418 => {
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.pc = 0x541A;
                if g.should_yield() { return; }
            }
            0x541A => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xC3D1, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xC3F9, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xC421, g.a);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12); g.write8(0xC449, g.a);
                g.tick(8); g.c = 0x28;
                g.tick(16); g.push16(0x542F); g.pc = 0x372F; return;
            }
            0x542F => {
                g.tick(12); g.a = g.read8(0xCC42);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x547F;
                    return;
                }
                g.tick(8);
                g.pc = 0x5436;
                if g.should_yield() { return; }
                continue;
            }
            0x5436 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x547F;
                    return;
                }
                g.tick(8);
                g.pc = 0x543D;
                if g.should_yield() { return; }
                continue;
            }
            0x543D => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD498, g.a);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(12); g.set_hl(0x5488);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.set_de(0x5454);
                g.tick(8); g.push16(g.de());
                g.tick(4); g.pc = g.hl(); return;
            }
            0x5454 => {
                g.tick(12); g.write8(0xCC42, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC47, g.a);
                g.tick(12); g.write8(0xCC48, g.a);
                g.tick(16); g.push16(0x5461); g.pc = 0x20DB; return;
            }
            0x5461 => {
                g.tick(12); g.a = g.read8(0xCC42);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x547C;
                    return;
                }
                g.tick(8);
                g.pc = 0x5467;
                if g.should_yield() { return; }
                continue;
            }
            0x5467 => {
                g.tick(12); g.a = g.read8(0xCC3D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5476;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x546D;
                if g.should_yield() { return; }
                continue;
            }
            0x546D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC47, g.a);
                g.tick(12); g.write8(0xCC48, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5476 => {
                g.tick(12); g.set_hl(0x5807);
                g.tick(16); g.push16(0x547C); g.pc = 0x3C36; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3d_547c(g: &mut Gb) {
    loop {
        match g.pc {
            0x547C => {
                g.tick(16);
                g.pc = 0x531B;
                return;
            }
            0x547F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC47, g.a);
                g.tick(12); g.write8(0xCC48, g.a);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x548E => {
                g.tick(12); g.set_hl(0xD162);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x561D;
                    return;
                }
                g.tick(12);
                g.pc = 0x5497;
                if g.should_yield() { return; }
                continue;
            }
            0x5497 => {
                g.tick(8); g.b = 0x03;
                g.pc = 0x5499;
                if g.should_yield() { return; }
            }
            0x5499 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x15);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5626;
                    return;
                }
                g.tick(12);
                g.pc = 0x549F;
                if g.should_yield() { return; }
                continue;
            }
            0x549F => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5499;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54A2;
                if g.should_yield() { return; }
                continue;
            }
            0x54A2 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x562F;
                    return;
                }
                g.tick(12);
                g.pc = 0x54A8;
                if g.should_yield() { return; }
                continue;
            }
            0x54A8 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x562F;
                    return;
                }
                g.tick(12);
                g.pc = 0x54AD;
                if g.should_yield() { return; }
                continue;
            }
            0x54AD => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x562F;
                    return;
                }
                g.tick(12);
                g.pc = 0x54B2;
                if g.should_yield() { return; }
                continue;
            }
            0x54B2 => {
                g.tick(12); g.a = g.read8(0xD18B);
                g.tick(8); g.alu_cp(0x38);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5638;
                    return;
                }
                g.tick(12);
                g.pc = 0x54BA;
                if g.should_yield() { return; }
                continue;
            }
            0x54BA => {
                g.tick(8); g.alu_cp(0x32);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5641;
                    return;
                }
                g.tick(12);
                g.pc = 0x54BF;
                if g.should_yield() { return; }
                continue;
            }
            0x54BF => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD1B7);
                g.tick(8); g.alu_cp(0x38);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5638;
                    return;
                }
                g.tick(12);
                g.pc = 0x54C8;
                if g.should_yield() { return; }
                continue;
            }
            0x54C8 => {
                g.tick(8); g.alu_cp(0x32);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5641;
                    return;
                }
                g.tick(12);
                g.pc = 0x54CD;
                if g.should_yield() { return; }
                continue;
            }
            0x54CD => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xD1E3);
                g.tick(8); g.alu_cp(0x38);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5638;
                    return;
                }
                g.tick(12);
                g.pc = 0x54D6;
                if g.should_yield() { return; }
                continue;
            }
            0x54D6 => {
                g.tick(8); g.alu_cp(0x32);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5641;
                    return;
                }
                g.tick(12);
                g.pc = 0x54DB;
                if g.should_yield() { return; }
                continue;
            }
            0x54DB => {
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(8); g.alu_cp(0x9C);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x564A;
                    return;
                }
                g.tick(12);
                g.pc = 0x54E2;
                if g.should_yield() { return; }
                continue;
            }
            0x54E2 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x54E4 => {
                g.tick(12); g.set_hl(0xD162);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x561D;
                    return;
                }
                g.tick(12);
                g.pc = 0x54ED;
                if g.should_yield() { return; }
                continue;
            }
            0x54ED => {
                g.tick(8); g.b = 0x03;
                g.pc = 0x54EF;
                if g.should_yield() { return; }
            }
            0x54EF => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x15);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5626;
                    return;
                }
                g.tick(12);
                g.pc = 0x54F5;
                if g.should_yield() { return; }
                continue;
            }
            0x54F1 => {
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5626;
                    return;
                }
                g.tick(12);
                g.pc = 0x54F5;
                if g.should_yield() { return; }
                continue;
            }
            0x54F5 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54EF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54F8;
                if g.should_yield() { return; }
                continue;
            }
            0x54F8 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x562F;
                    return;
                }
                g.tick(12);
                g.pc = 0x54FE;
                if g.should_yield() { return; }
                continue;
            }
            0x54FE => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x562F;
                    return;
                }
                g.tick(12);
                g.pc = 0x5503;
                if g.should_yield() { return; }
                continue;
            }
            0x5503 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x562F;
                    return;
                }
                g.tick(12);
                g.pc = 0x5508;
                if g.should_yield() { return; }
                continue;
            }
            0x5508 => {
                g.tick(12); g.a = g.read8(0xD18B);
                g.tick(8); g.alu_cp(0x15);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x566E;
                    return;
                }
                g.tick(12);
                g.pc = 0x5510;
                if g.should_yield() { return; }
                continue;
            }
            0x5510 => {
                g.tick(8); g.alu_cp(0x0F);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5677;
                    return;
                }
                g.tick(12);
                g.pc = 0x5515;
                if g.should_yield() { return; }
                continue;
            }
            0x5515 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD1B7);
                g.tick(8); g.alu_cp(0x15);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x566E;
                    return;
                }
                g.tick(12);
                g.pc = 0x551E;
                if g.should_yield() { return; }
                continue;
            }
            0x551E => {
                g.tick(8); g.alu_cp(0x0F);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5677;
                    return;
                }
                g.tick(12);
                g.pc = 0x5523;
                if g.should_yield() { return; }
                continue;
            }
            0x5523 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xD1E3);
                g.tick(8); g.alu_cp(0x15);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x566E;
                    return;
                }
                g.tick(12);
                g.pc = 0x552C;
                if g.should_yield() { return; }
                continue;
            }
            0x552C => {
                g.tick(8); g.alu_cp(0x0F);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5677;
                    return;
                }
                g.tick(12);
                g.pc = 0x5531;
                if g.should_yield() { return; }
                continue;
            }
            0x5531 => {
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(8); g.alu_cp(0x33);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5680;
                    return;
                }
                g.tick(12);
                g.pc = 0x5538;
                if g.should_yield() { return; }
                continue;
            }
            0x5538 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x553A => {
                g.tick(12); g.set_hl(0xD162);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x561D;
                    return;
                }
                g.tick(12);
                g.pc = 0x5543;
                if g.should_yield() { return; }
                continue;
            }
            0x5543 => {
                g.tick(8); g.b = 0x03;
                g.pc = 0x5545;
                if g.should_yield() { return; }
            }
            0x5545 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x15);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5626;
                    return;
                }
                g.tick(12);
                g.pc = 0x554B;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3d_554b(g: &mut Gb) {
    loop {
        match g.pc {
            0x554B => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5545;
                    return;
                }
                g.tick(8);
                g.pc = 0x554E;
                if g.should_yield() { return; }
                continue;
            }
            0x554E => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x562F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5554;
                if g.should_yield() { return; }
                continue;
            }
            0x5554 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x562F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5559;
                if g.should_yield() { return; }
                continue;
            }
            0x5559 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x562F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x555E;
                if g.should_yield() { return; }
                continue;
            }
            0x555E => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x710F);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x556C); g.pc = 0x3E84; return;
            }
            0x556C => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x56AD;
                    return;
                }
                g.tick(12);
                g.pc = 0x5570;
                if g.should_yield() { return; }
                continue;
            }
            0x5570 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x710F);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x557E); g.pc = 0x3E84; return;
            }
            0x557E => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x56AD;
                    return;
                }
                g.tick(12);
                g.pc = 0x5582;
                if g.should_yield() { return; }
                continue;
            }
            0x5582 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x710F);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x5590); g.pc = 0x3E84; return;
            }
            0x5590 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x56AD;
                    return;
                }
                g.tick(12);
                g.pc = 0x5594;
                if g.should_yield() { return; }
                continue;
            }
            0x5594 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.b = 0x03;
                g.pc = 0x5598;
                if g.should_yield() { return; }
            }
            0x5598 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x450B);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_de(0xCD6D);
                g.tick(12); g.set_bc(0x0002);
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x55B0); g.pc = 0x009D; return;
            }
            0x55B0 => {
                g.tick(12); g.set_hl(0xCD6D);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.set_de(0xCD6D);
                g.tick(12); g.set_bc(0x0014);
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x55C1); g.pc = 0x009D; return;
            }
            0x55C1 => {
                g.tick(12); g.set_hl(0xCD6D);
                g.pc = 0x55C4;
                if g.should_yield() { return; }
            }
            0x55C4 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x50);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55C4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55C9;
                if g.should_yield() { return; }
                continue;
            }
            0x55C9 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x07);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5689;
                    return;
                }
                g.tick(12);
                g.pc = 0x55CF;
                if g.should_yield() { return; }
                continue;
            }
            0x55CF => {
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.alu_cp(0x51);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5689;
                    return;
                }
                g.tick(12);
                g.pc = 0x55DC;
                if g.should_yield() { return; }
                continue;
            }
            0x55DC => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_sub(0xB9);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_sbc(0x01);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x569B;
                    return;
                }
                g.tick(12);
                g.pc = 0x55E5;
                if g.should_yield() { return; }
                continue;
            }
            0x55E5 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5598;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55EB;
                if g.should_yield() { return; }
                continue;
            }
            0x55EB => {
                g.tick(12); g.a = g.read8(0xD18B);
                g.tick(8); g.alu_cp(0x1F);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5653;
                    return;
                }
                g.tick(12);
                g.pc = 0x55F3;
                if g.should_yield() { return; }
                continue;
            }
            0x55F3 => {
                g.tick(8); g.alu_cp(0x19);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x565C;
                    return;
                }
                g.tick(12);
                g.pc = 0x55F8;
                if g.should_yield() { return; }
                continue;
            }
            0x55F8 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD1B7);
                g.tick(8); g.alu_cp(0x1F);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5653;
                    return;
                }
                g.tick(12);
                g.pc = 0x5601;
                if g.should_yield() { return; }
                continue;
            }
            0x5601 => {
                g.tick(8); g.alu_cp(0x19);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x565C;
                    return;
                }
                g.tick(12);
                g.pc = 0x5606;
                if g.should_yield() { return; }
                continue;
            }
            0x5606 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xD1E3);
                g.tick(8); g.alu_cp(0x1F);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5653;
                    return;
                }
                g.tick(12);
                g.pc = 0x560F;
                if g.should_yield() { return; }
                continue;
            }
            0x560F => {
                g.tick(8); g.alu_cp(0x19);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x565C;
                    return;
                }
                g.tick(12);
                g.pc = 0x5614;
                if g.should_yield() { return; }
                continue;
            }
            0x5614 => {
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(8); g.alu_cp(0x51);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5665;
                    return;
                }
                g.tick(12);
                g.pc = 0x561B;
                if g.should_yield() { return; }
                continue;
            }
            0x561B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x561D => {
                g.tick(12); g.set_hl(0x57BC);
                g.tick(16); g.push16(0x5623); g.pc = 0x3C36; return;
            }
            0x5623 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5626 => {
                g.tick(12); g.set_hl(0x57C1);
                g.tick(16); g.push16(0x562C); g.pc = 0x3C36; return;
            }
            0x562C => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x562F => {
                g.tick(12); g.set_hl(0x57C6);
                g.tick(16); g.push16(0x5635); g.pc = 0x3C36; return;
            }
            0x5635 => {
                g.tick(8); g.a = 0x03;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5638 => {
                g.tick(12); g.set_hl(0x57CB);
                g.tick(16); g.push16(0x563E); g.pc = 0x3C36; return;
            }
            0x563E => {
                g.tick(8); g.a = 0x04;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5641 => {
                g.tick(12); g.set_hl(0x57D0);
                g.tick(16); g.push16(0x5647); g.pc = 0x3C36; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

