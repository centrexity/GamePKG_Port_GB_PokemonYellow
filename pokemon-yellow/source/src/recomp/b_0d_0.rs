// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x0D (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_0d_40ee(g: &mut Gb) {
    loop {
        match g.pc {
            0x40EE => {
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x77);
                g.tick(8); g.push16(0x40F5); g.pc = 0x0038; return;
            }
            0x40F5 => {
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0xAA50;
                    return;
                }
                g.tick(12);
                g.pc = 0x40FB;
                if g.should_yield() { return; }
                continue;
            }
            0x40FB => {
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4);
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); let v_t = g.h; g.alu_and(v_t);
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_and(v_t);
                g.tick(8); g.alu_add(0x39);
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_t = g.h; g.c = v_t;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4114;
                if g.should_yield() { return; }
                continue;
            }
            0x4114 => {
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(8); g.alu_add_hl(g.sp);
                g.tick(8); g.e = 0xAB;
                g.tick(8); g.alu_add(0xE3);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); g.a = g.read8(0xFF00 | (g.c as u16));
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4); let v_t = g.l; g.alu_or(v_t);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.alu_xor(0xA3);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4125;
                if g.should_yield() { return; }
                continue;
            }
            0x4125 => {
                g.tick(4); let v_t = g.h; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.d; g.alu_xor(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.h; g.alu_or(v_t);
                g.tick(4); let v_t = g.e; g.alu_xor(v_t);
                g.tick(4); let v_t = g.c; g.l = v_t;
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x412D;
                if g.should_yield() { return; }
                continue;
            }
            0x412D => {
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(8); g.push16(0x4130); g.pc = 0x0038; return;
            }
            0x4130 => {
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(4); let v_t = g.h; g.alu_cp(v_t);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_and(v_t);
                g.tick(8); g.alu_sbc(0x72);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.l; g.alu_xor(v_t);
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(8); g.push16(0x413B); g.pc = 0x0000; return;
            }
            0x413B => {
                g.tick(8); g.e = 0x17;
                g.tick(8); g.push16(0x413E); g.pc = 0x0038; return;
            }
            0x47F0 => {
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(8); g.push16(0x47F2); g.pc = 0x0038; return;
            }
            0x47F2 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.h; g.l = v_t;
                g.tick(4); let v_t = g.e; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.write8(0x9431, (g.sp & 0xFF) as u8); g.write8(0x9432, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                g.tick(4); let v_t = g.a; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4E15;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4807;
                if g.should_yield() { return; }
                continue;
            }
            0x4807 => {
                g.tick(12); g.a = g.read8(0x943A);
                g.tick(4); let v_t = g.h; g.e = v_t;
                g.pc = 0x480B;
                return;
            }
            0x4DE7 => {
                g.tick(8); g.push16(0x4DE8); g.pc = 0x0028; return;
            }
            0x4E15 => {
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_and(v_t);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4DE7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E1E;
                if g.should_yield() { return; }
                continue;
            }
            0x4E1E => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(8); g.alu_and(0x4C);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.h = v_t;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4E29;
                if g.should_yield() { return; }
                continue;
            }
            0x4E29 => {
                g.tick(4); let v_t = g.b; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0x2956);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.pc = 0x4E2F;
                return;
            }
            0x7530 => {
                g.tick(16); g.push16(0x7533); g.pc = 0x36EC; return;
            }
            0x7533 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF0C, g.a);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0x6F0E);
                g.tick(16); g.push16(0x753F); g.pc = 0x3E84; return;
            }
            0x753F => {
                g.tick(12); g.set_hl(0x75B8);
                g.tick(16); g.push16(0x7545); g.pc = 0x3C36; return;
            }
            0x7545 => {
                g.tick(16); g.push16(0x7548); g.pc = 0x35EF; return;
            }
            0x7548 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x75A8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x754E;
                if g.should_yield() { return; }
                continue;
            }
            0x754E => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(12); g.set_hl(0xCD4F);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x02);
                g.tick(8); g.a = 0x4C;
                g.tick(16); g.push16(0x755E); g.pc = 0x3EB4; return;
            }
            0x755E => {
                g.tick(16); g.push16(0x7561); g.pc = 0x3DD8; return;
            }
            0x7561 => {
                g.tick(16); g.push16(0x7564); g.pc = 0x7AD8; return;
            }
            0x7564 => {
                g.tick(16); g.push16(0x7567); g.pc = 0x3683; return;
            }
            0x7567 => {
                g.tick(8); g.b = 0x05;
                g.tick(16); g.push16(0x756C); g.pc = 0x3E05; return;
            }
            0x756C => {
                g.tick(16); g.push16(0x756F); g.pc = 0x3DDB; return;
            }
            0x756F => {
                g.tick(16); g.push16(0x7572); g.pc = 0x3DE0; return;
            }
            0x7572 => {
                g.tick(8); g.a = 0xE4;
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(16); g.push16(0x7579); g.pc = 0x3040; return;
            }
            0x7579 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD095, g.a);
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(12); g.set_bc(0x0014);
                g.tick(16); g.push16(0x758B); g.pc = 0x166E; return;
            }
            0x758B => {
                g.tick(16); g.push16(0x758E); g.pc = 0x75BD; return;
            }
            0x758E => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD095, g.a);
                g.tick(16); g.push16(0x759A); g.pc = 0x3DD8; return;
            }
            0x759A => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16); g.push16(0x75A2); g.pc = 0x3E03; return;
            }
            0x75A2 => {
                g.tick(16); g.push16(0x75A5); g.pc = 0x3E1E; return;
            }
            0x75A5 => {
                g.tick(16); g.push16(0x75A8); g.pc = 0x2F83; return;
            }
            0x75A8 => {
                g.tick(16); g.push16(0x75AB); g.pc = 0x36F8; return;
            }
            0x75AB => {
                g.tick(16); g.push16(0x75AE); g.pc = 0x3DDB; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0d_75ae(g: &mut Gb) {
    loop {
        match g.pc {
            0x75AE => {
                g.tick(16); g.push16(0x75B1); g.pc = 0x3DE0; return;
            }
            0x75B1 => {
                g.tick(12); g.a = g.read8(0xCC5E);
                g.tick(8); g.push16(g.af());
                g.tick(16);
                g.pc = 0x28D8;
                return;
            }
            0x75BD => {
                g.tick(16); g.push16(0x75C0); g.pc = 0x7981; return;
            }
            0x75C0 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xCD4A);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x75C9); g.pc = 0x798C; return;
            }
            0x75C9 => {
                g.tick(12); g.set_hl(0x7693);
                g.tick(16); g.push16(0x75CF); g.pc = 0x3C36; return;
            }
            0x75CF => {
                g.tick(16); g.push16(0x75D2); g.pc = 0x370F; return;
            }
            0x75D2 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCC29, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCC28, g.a);
                g.tick(8); g.a = 0x0C;
                g.tick(12); g.write8(0xCC24, g.a);
                g.tick(8); g.a = 0x0F;
                g.tick(12); g.write8(0xCC25, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.write8(0xCC2A, g.a);
                g.tick(12); g.write8(0xCC37, g.a);
                g.tick(12); g.set_hl(0xC48A);
                g.tick(12); g.set_bc(0x0504);
                g.tick(16); g.push16(0x75F9); g.pc = 0x16F0; return;
            }
            0x75F9 => {
                g.tick(12); g.set_hl(0xC4A0);
                g.tick(12); g.set_de(0x7685);
                g.tick(16); g.push16(0x7602); g.pc = 0x1723; return;
            }
            0x7602 => {
                g.tick(16); g.push16(0x7605); g.pc = 0x3AAB; return;
            }
            0x7605 => {
                g.tick(8); g.alu_and(0x02);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x371B;
                    return;
                }
                g.tick(12);
                g.pc = 0x760A;
                if g.should_yield() { return; }
                continue;
            }
            0x760A => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0x03;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(12); g.write8(0xCD50, g.a);
                g.tick(12); g.set_hl(0xD5A3);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7628;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x761C;
                if g.should_yield() { return; }
                continue;
            }
            0x761C => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7628;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7620;
                if g.should_yield() { return; }
                continue;
            }
            0x7620 => {
                g.tick(12); g.set_hl(0x769D);
                g.tick(16); g.push16(0x7626); g.pc = 0x3C36; return;
            }
            0x7626 => {
                g.tick(12);
                g.pc = 0x75D2;
                if g.should_yield() { return; }
                continue;
            }
            0x7628 => {
                g.tick(16); g.push16(0x762B); g.pc = 0x371B; return;
            }
            0x762B => {
                g.tick(16); g.push16(0x762E); g.pc = 0x796E; return;
            }
            0x762E => {
                g.tick(16); g.push16(0x7631); g.pc = 0x7A05; return;
            }
            0x7631 => {
                g.tick(16); g.push16(0x7634); g.pc = 0x76A7; return;
            }
            0x7634 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.set_hl(0xCD4D);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x763F); g.pc = 0x373E; return;
            }
            0x763F => {
                g.tick(8); g.a = 0xC0;
                g.tick(16); g.push16(0x7644); g.pc = 0x2238; return;
            }
            0x7644 => {
                g.tick(12); g.set_hl(0x7698);
                g.tick(16); g.push16(0x764A); g.pc = 0x3C36; return;
            }
            0x764A => {
                g.tick(16); g.push16(0x764D); g.pc = 0x76D4; return;
            }
            0x764D => {
                g.tick(16); g.push16(0x7650); g.pc = 0x77AF; return;
            }
            0x7650 => {
                g.tick(12); g.set_hl(0xD5A3);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7662;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7657;
                if g.should_yield() { return; }
                continue;
            }
            0x7657 => {
                g.tick(12); g.set_hl(0x768E);
                g.tick(16); g.push16(0x765D); g.pc = 0x3C36; return;
            }
            0x765D => {
                g.tick(8); g.c = 0x3C;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x7662 => {
                g.tick(12); g.set_hl(0x76A2);
                g.tick(16); g.push16(0x7668); g.pc = 0x3C36; return;
            }
            0x7668 => {
                g.tick(12); g.set_hl(0xC49E);
                g.tick(12); g.set_bc(0x0D0F);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD12B, g.a);
                g.tick(8); g.a = 0x14;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x767A); g.pc = 0x3010; return;
            }
            0x767A => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x767F;
                if g.should_yield() { return; }
                continue;
            }
            0x767F => {
                g.tick(16); g.push16(0x7682); g.pc = 0x79FE; return;
            }
            0x7682 => {
                g.tick(16);
                g.pc = 0x75BD;
                if g.should_yield() { return; }
                continue;
            }
            0x76A7 => {
                g.tick(12); g.set_hl(0xCD4C);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x76AD;
                if g.should_yield() { return; }
                continue;
            }
            0x76AD => {
                g.tick(12); g.a = g.read8(0xD095);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x76C8;
                    return;
                }
                g.tick(8);
                g.pc = 0x76B3;
                if g.should_yield() { return; }
                continue;
            }
            0x76B3 => {
                g.tick(16); g.push16(0x76B6); g.pc = 0x3E6D; return;
            }
            0x76B6 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x76CB;
                    return;
                }
                g.tick(8);
                g.pc = 0x76B9;
                if g.should_yield() { return; }
                continue;
            }
            0x76B9 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC5B);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x76D1;
                    return;
                }
                g.tick(8);
                g.pc = 0x76C0;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0d_76c0(g: &mut Gb) {
    loop {
        match g.pc {
            0x76C0 => {
                g.tick(8); g.a = 0xD2;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x76C8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x76C5;
                if g.should_yield() { return; }
                continue;
            }
            0x76C5 => {
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x76C8 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x76CB => {
                g.tick(8); g.a = 0x3C;
                g.tick(12); g.write8(0xD095, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x76D1 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x76D4 => {
                g.tick(8); g.c = 0x14;
                g.pc = 0x76D6;
                if g.should_yield() { return; }
            }
            0x76D6 => {
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x76DA); g.pc = 0x7A43; return;
            }
            0x76DA => {
                g.tick(16); g.push16(0x76DD); g.pc = 0x7A53; return;
            }
            0x76DD => {
                g.tick(16); g.push16(0x76E0); g.pc = 0x7A63; return;
            }
            0x76E0 => {
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x76E5); g.pc = 0x372F; return;
            }
            0x76E5 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x76D6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x76E9;
                if g.should_yield() { return; }
                continue;
            }
            0x76E9 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.pc = 0x76ED;
                if g.should_yield() { return; }
            }
            0x76ED => {
                g.tick(16); g.push16(0x76F0); g.pc = 0x7AB2; return;
            }
            0x76F0 => {
                g.tick(16); g.push16(0x76F3); g.pc = 0x7706; return;
            }
            0x76F3 => {
                g.tick(16); g.push16(0x76F6); g.pc = 0x7722; return;
            }
            0x76F6 => {
                g.tick(16); g.push16(0x76F9); g.pc = 0x773E; return;
            }
            0x76F9 => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x76FA;
                if g.should_yield() { return; }
                continue;
            }
            0x76FA => {
                g.tick(12); g.a = g.read8(0xCF1A);
                g.tick(8); g.alu_xor(0x01);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16); g.push16(0x7704); g.pc = 0x372F; return;
            }
            0x7704 => {
                g.tick(12);
                g.pc = 0x76ED;
                if g.should_yield() { return; }
                continue;
            }
            0x7706 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x771F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x770D;
                if g.should_yield() { return; }
                continue;
            }
            0x770D => {
                g.tick(12); g.set_de(0xCD3E);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); g.op_rra();
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x771F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7714;
                if g.should_yield() { return; }
                continue;
            }
            0x7714 => {
                g.tick(12); g.set_hl(0xCD4D);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x771A;
                if g.should_yield() { return; }
                continue;
            }
            0x771A => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(16); g.push16(0x771E); g.pc = 0x7753; return;
            }
            0x771E => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x771F;
                if g.should_yield() { return; }
                continue;
            }
            0x771F => {
                g.tick(16);
                g.pc = 0x7A43;
                return;
            }
            0x7722 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x773B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7729;
                if g.should_yield() { return; }
                continue;
            }
            0x7729 => {
                g.tick(12); g.set_de(0xCD3F);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); g.op_rra();
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x773B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7730;
                if g.should_yield() { return; }
                continue;
            }
            0x7730 => {
                g.tick(12); g.set_hl(0xCD4E);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7736;
                if g.should_yield() { return; }
                continue;
            }
            0x7736 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(16); g.push16(0x773A); g.pc = 0x7779; return;
            }
            0x773A => {
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x773B;
                if g.should_yield() { return; }
                continue;
            }
            0x773B => {
                g.tick(16);
                g.pc = 0x7A53;
                return;
            }
            0x773E => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x774E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7745;
                if g.should_yield() { return; }
                continue;
            }
            0x7745 => {
                g.tick(12); g.set_de(0xCD40);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); g.op_rra();
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x774E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x774C;
                if g.should_yield() { return; }
                continue;
            }
            0x774C => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x774E => {
                g.tick(16); g.push16(0x7751); g.pc = 0x7A63; return;
            }
            0x7751 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0d_7753(g: &mut Gb) {
    loop {
        match g.pc {
            0x7753 => {
                g.tick(16); g.push16(0x7756); g.pc = 0x78ED; return;
            }
            0x7756 => {
                g.tick(12); g.set_hl(0xCD41);
                g.tick(12); g.a = g.read8(0xCD4C);
                g.tick(8); g.alu_and(0x80);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7767;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7760;
                if g.should_yield() { return; }
                continue;
            }
            0x7760 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x0A);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7772;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7766;
                if g.should_yield() { return; }
                continue;
            }
            0x7766 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7767 => {
                g.tick(8); g.c = 0x03;
                g.pc = 0x7769;
                if g.should_yield() { return; }
            }
            0x7769 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x02);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7772;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x776E;
                if g.should_yield() { return; }
                continue;
            }
            0x776E => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7769;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7771;
                if g.should_yield() { return; }
                continue;
            }
            0x7771 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7772 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0xCD4D);
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7779 => {
                g.tick(16); g.push16(0x777C); g.pc = 0x78E1; return;
            }
            0x777C => {
                g.tick(12); g.a = g.read8(0xCD4C);
                g.tick(8); g.alu_and(0x80);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7789;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7783;
                if g.should_yield() { return; }
                continue;
            }
            0x7783 => {
                g.tick(16); g.push16(0x7786); g.pc = 0x7795; return;
            }
            0x7786 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7787;
                if g.should_yield() { return; }
                continue;
            }
            0x7787 => {
                g.tick(12);
                g.pc = 0x7790;
                if g.should_yield() { return; }
                continue;
            }
            0x7789 => {
                g.tick(16); g.push16(0x778C); g.pc = 0x7795; return;
            }
            0x778C => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x07);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7790;
                if g.should_yield() { return; }
                continue;
            }
            0x7790 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD4E, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7795 => {
                g.tick(12); g.set_hl(0xCD41);
                g.tick(12); g.set_de(0xCD44);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x779E;
                if g.should_yield() { return; }
                continue;
            }
            0x779E => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x77A2;
                if g.should_yield() { return; }
                continue;
            }
            0x77A2 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x77A5;
                if g.should_yield() { return; }
                continue;
            }
            0x77A5 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x77A8;
                if g.should_yield() { return; }
                continue;
            }
            0x77A8 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x77AC;
                if g.should_yield() { return; }
                continue;
            }
            0x77AC => {
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x77AF => {
                g.tick(16); g.push16(0x77B2); g.pc = 0x78D5; return;
            }
            0x77B2 => {
                g.tick(12); g.a = g.read8(0xCD50);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x77DA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x77B9;
                if g.should_yield() { return; }
                continue;
            }
            0x77B9 => {
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x77F6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x77BD;
                if g.should_yield() { return; }
                continue;
            }
            0x77BD => {
                g.tick(12); g.set_hl(0xCD41);
                g.tick(12); g.set_de(0xCD45);
                g.tick(12); g.set_bc(0xCD49);
                g.tick(16); g.push16(0x77C9); g.pc = 0x78CF; return;
            }
            0x77C9 => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x782B;
                    return;
                }
                g.tick(12);
                g.pc = 0x77CC;
                if g.should_yield() { return; }
                continue;
            }
            0x77CC => {
                g.tick(12); g.set_hl(0xCD43);
                g.tick(12); g.set_de(0xCD45);
                g.tick(12); g.set_bc(0xCD47);
                g.tick(16); g.push16(0x77D8); g.pc = 0x78CF; return;
            }
            0x77D8 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x782B;
                    return;
                }
                g.tick(8);
                g.pc = 0x77DA;
                if g.should_yield() { return; }
                continue;
            }
            0x77DA => {
                g.tick(12); g.set_hl(0xCD43);
                g.tick(12); g.set_de(0xCD46);
                g.tick(12); g.set_bc(0xCD49);
                g.tick(16); g.push16(0x77E6); g.pc = 0x78CF; return;
            }
            0x77E6 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x782B;
                    return;
                }
                g.tick(8);
                g.pc = 0x77E8;
                if g.should_yield() { return; }
                continue;
            }
            0x77E8 => {
                g.tick(12); g.set_hl(0xCD41);
                g.tick(12); g.set_de(0xCD44);
                g.tick(12); g.set_bc(0xCD47);
                g.tick(16); g.push16(0x77F4); g.pc = 0x78CF; return;
            }
            0x77F4 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x782B;
                    return;
                }
                g.tick(8);
                g.pc = 0x77F6;
                if g.should_yield() { return; }
                continue;
            }
            0x77F6 => {
                g.tick(12); g.set_hl(0xCD42);
                g.tick(12); g.set_de(0xCD45);
                g.tick(12); g.set_bc(0xCD48);
                g.tick(16); g.push16(0x7802); g.pc = 0x78CF; return;
            }
            0x7802 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x782B;
                    return;
                }
                g.tick(8);
                g.pc = 0x7804;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0d_7804(g: &mut Gb) {
    loop {
        match g.pc {
            0x7804 => {
                g.tick(12); g.a = g.read8(0xCD4C);
                g.tick(8); g.alu_and(0xC0);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7811;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x780B;
                if g.should_yield() { return; }
                continue;
            }
            0x780B => {
                g.tick(12); g.set_hl(0xCD4F);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x781C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7811;
                if g.should_yield() { return; }
                continue;
            }
            0x7811 => {
                g.tick(12); g.set_hl(0x78CA);
                g.tick(16); g.push16(0x7817); g.pc = 0x3C36; return;
            }
            0x7817 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC002, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x781C => {
                g.tick(16); g.push16(0x781F); g.pc = 0x7A63; return;
            }
            0x781F => {
                g.tick(16); g.push16(0x7822); g.pc = 0x1E64; return;
            }
            0x7822 => {
                g.tick(16); g.push16(0x7825); g.pc = 0x7A63; return;
            }
            0x7825 => {
                g.tick(16); g.push16(0x7828); g.pc = 0x1E64; return;
            }
            0x7828 => {
                g.tick(16);
                g.pc = 0x77AF;
                return;
            }
            0x782B => {
                g.tick(12); g.a = g.read8(0xCD4C);
                g.tick(8); g.alu_and(0xC0);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x781C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7832;
                if g.should_yield() { return; }
                continue;
            }
            0x7832 => {
                g.tick(8); g.alu_and(0x80);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x783B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7836;
                if g.should_yield() { return; }
                continue;
            }
            0x7836 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x07);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x781C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x783B;
                if g.should_yield() { return; }
                continue;
            }
            0x783B => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_sub(0x02);
                g.tick(12); g.write8(0xCD41, g.a);
                g.tick(12); g.set_hl(0x78A5);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.set_de(0xCF4A);
                g.tick(12); g.set_bc(0x0004);
                g.tick(16); g.push16(0x7859); g.pc = 0x00B1; return;
            }
            0x7859 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0x785F);
                g.tick(8); g.push16(g.de());
                g.tick(4); g.pc = g.hl(); return;
            }
            0x785F => {
                g.tick(8); g.a = g.read8(0xFF47);
                g.tick(8); g.alu_xor(0x40);
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x7868); g.pc = 0x3021; return;
            }
            0x7868 => {
                g.tick(8); g.c = 0x05;
                g.tick(16); g.push16(0x786D); g.pc = 0x372F; return;
            }
            0x786D => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x785F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7870;
                if g.should_yield() { return; }
                continue;
            }
            0x7870 => {
                g.tick(12); g.set_hl(0xCD4A);
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x7879); g.pc = 0x798C; return;
            }
            0x7879 => {
                g.tick(12); g.set_hl(0x7892);
                g.tick(16); g.push16(0x787F); g.pc = 0x3C36; return;
            }
            0x787F => {
                g.tick(16); g.push16(0x7882); g.pc = 0x3852; return;
            }
            0x7882 => {
                g.tick(16); g.push16(0x7885); g.pc = 0x7998; return;
            }
            0x7885 => {
                g.tick(16); g.push16(0x7888); g.pc = 0x798C; return;
            }
            0x7888 => {
                g.tick(8); g.a = 0xE4;
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(16); g.push16(0x788F); g.pc = 0x3040; return;
            }
            0x788F => {
                g.tick(16);
                g.pc = 0x7817;
                if g.should_yield() { return; }
                continue;
            }
            0x7893 => {
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x7897); g.pc = 0x7955; return;
            }
            0x7897 => {
                g.tick(12); g.set_hl(0x78A0);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x78BD => {
                g.tick(8); g.sp = g.hl();
                g.tick(8); g.alu_or(0xF6);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x78C1;
                if g.should_yield() { return; }
            }
            0x78C1 => {
                g.tick(8); g.push16(0x78C2); g.pc = 0x0030; return;
            }
            0x78C2 => {
                g.tick(8); g.alu_or(0xF6);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x78C5;
                if g.should_yield() { return; }
            }
            0x78C5 => {
                g.tick(8); g.alu_cp(0x50);
                g.pc = 0x78C7;
                if g.should_yield() { return; }
            }
            0x78C7 => {
                g.tick(8); g.push16(0x78C8); g.pc = 0x0030; return;
            }
            0x78C8 => {
                g.tick(4); if !g.ime { g.ime_delay = 1; }
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x78CA; if g.should_yield() { return; }
                g.tick(4); g.op_rla();
                g.tick(8); g.push16(0x78CC); g.pc = 0x0028; return;
            }
            0x78CC => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x78CF;
                if g.should_yield() { return; }
            }
            0x78CF => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x78D2;
                if g.should_yield() { return; }
                continue;
            }
            0x78D2 => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x78D5 => {
                g.tick(12); g.set_de(0xCD47);
                g.tick(12); g.set_hl(0x7C5D);
                g.tick(12); g.a = g.read8(0xCD40);
                g.tick(16); g.push16(0x78E1); g.pc = 0x78F6; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0d_78e1(g: &mut Gb) {
    loop {
        match g.pc {
            0x78E1 => {
                g.tick(12); g.set_de(0xCD44);
                g.tick(12); g.set_hl(0x7C39);
                g.tick(12); g.a = g.read8(0xCD3F);
                g.tick(16); g.push16(0x78ED); g.pc = 0x78F6; return;
            }
            0x78ED => {
                g.tick(12); g.set_de(0xCD41);
                g.tick(12); g.set_hl(0x7C15);
                g.tick(12); g.a = g.read8(0xCD3E);
                g.pc = 0x78F6;
                if g.should_yield() { return; }
            }
            0x78F6 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.c = 0x03;
                g.pc = 0x78FC;
                if g.should_yield() { return; }
            }
            0x78FC => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x78FC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7903;
                if g.should_yield() { return; }
                continue;
            }
            0x7903 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7904 => {
                g.tick(12); g.set_hl(0xD095);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x790C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x790B;
                if g.should_yield() { return; }
                continue;
            }
            0x790B => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.pc = 0x790C;
                if g.should_yield() { return; }
            }
            0x790C => {
                g.tick(8); g.b = 0x02;
                g.tick(12); g.set_de(0x0008);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7912 => {
                g.tick(12); g.set_hl(0xD095);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x791A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7919;
                if g.should_yield() { return; }
                continue;
            }
            0x7919 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.pc = 0x791A;
                if g.should_yield() { return; }
            }
            0x791A => {
                g.tick(8); g.b = 0x04;
                g.tick(12); g.set_de(0x000F);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7920 => {
                g.tick(8); g.a = 0x94;
                g.tick(16); g.push16(0x7925); g.pc = 0x2238; return;
            }
            0x7925 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD4C, g.a);
                g.tick(8); g.b = 0x08;
                g.tick(12); g.set_de(0x0064);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x792F => {
                g.tick(12); g.set_hl(0x794F);
                g.tick(16); g.push16(0x7935); g.pc = 0x3C36; return;
            }
            0x7935 => {
                g.tick(8); g.a = 0x89;
                g.tick(16); g.push16(0x793A); g.pc = 0x2238; return;
            }
            0x793A => {
                g.tick(16); g.push16(0x793D); g.pc = 0x3E6D; return;
            }
            0x793D => {
                g.tick(8); g.alu_cp(0x80);
                g.tick(8); g.a = 0x00;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7946;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7943;
                if g.should_yield() { return; }
                continue;
            }
            0x7943 => {
                g.tick(12); g.write8(0xCD4C, g.a);
                g.pc = 0x7946;
                if g.should_yield() { return; }
            }
            0x7946 => {
                g.tick(12); g.write8(0xD095, g.a);
                g.tick(8); g.b = 0x14;
                g.tick(12); g.set_de(0x012C);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7955 => {
                g.tick(12); g.set_hl(0xC4BA);
                g.tick(12); g.a = g.read8(0xCD41);
                g.tick(8); g.alu_add(0x25);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.set_de(0xFFEC);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC4F2);
                g.tick(8); g.write8(g.hl(), 0xEE);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x796E => {
                g.tick(12); g.set_hl(0xCD4B);
                g.tick(12); g.a = g.read8(0xCD50);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.set_de(0xD5A4);
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0x0C;
                g.tick(16); g.push16(0x7981); g.pc = 0x3EB4; return;
            }
            0x7981 => {
                g.tick(12); g.set_hl(0xC3B9);
                g.tick(12); g.set_de(0xD5A3);
                g.tick(8); g.c = 0x02;
                g.tick(16);
                g.pc = 0x13AD;
                return;
            }
            0x798C => {
                g.tick(12); g.set_hl(0xC3BF);
                g.tick(12); g.set_de(0xCD4A);
                g.tick(12); g.set_bc(0x8204);
                g.tick(16);
                g.pc = 0x3C5B;
                return;
            }
            0x7998 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xC002, g.a);
                g.tick(16); g.push16(0x79A0); g.pc = 0x373E; return;
            }
            0x79A0 => {
                g.tick(12); g.set_hl(0xCD46);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD08A, g.a);
                g.pc = 0x79AC;
                if g.should_yield() { return; }
            }
            0x79AC => {
                g.tick(12); g.a = g.read8(0xCD4B);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xCD4A);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(4); let v_t = g.l; g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x79B6;
                if g.should_yield() { return; }
                continue;
            }
            0x79B6 => {
                g.tick(12); g.set_de(0xFFFF);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xCD4B, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xCD4A, g.a);
                g.tick(12); g.set_hl(0xCD47);
                g.tick(12); g.set_de(0xD5A4);
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0x0B;
                g.tick(16); g.push16(0x79CF); g.pc = 0x3EB4; return;
            }
            0x79CF => {
                g.tick(16); g.push16(0x79D2); g.pc = 0x7981; return;
            }
            0x79D2 => {
                g.tick(16); g.push16(0x79D5); g.pc = 0x798C; return;
            }
            0x79D5 => {
                g.tick(8); g.a = 0xBF;
                g.tick(16); g.push16(0x79DA); g.pc = 0x2238; return;
            }
            0x79DA => {
                g.tick(12); g.a = g.read8(0xD08A);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x79EB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x79E0;
                if g.should_yield() { return; }
                continue;
            }
            0x79E0 => {
                g.tick(8); g.a = g.read8(0xFF48);
                g.tick(8); g.alu_xor(0x40);
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(16); g.push16(0x79E9); g.pc = 0x3040; return;
            }
            0x79E9 => {
                g.tick(8); g.a = 0x05;
                g.pc = 0x79EB;
                if g.should_yield() { return; }
            }
            0x79EB => {
                g.tick(12); g.write8(0xD08A, g.a);
                g.tick(12); g.a = g.read8(0xCD41);
                g.tick(8); g.alu_cp(0x07);
                g.tick(8); g.c = 0x08;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x79F9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x79F7;
                if g.should_yield() { return; }
                continue;
            }
            0x79F7 => {
                g.tick(8);
                let v_r = g.cb_srl(g.c); g.c = v_r;
                g.pc = 0x79F9;
                if g.should_yield() { return; }
            }
            0x79F9 => {
                g.tick(16); g.push16(0x79FC); g.pc = 0x372F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0d_79fc(g: &mut Gb) {
    loop {
        match g.pc {
            0x79FC => {
                g.tick(12);
                g.pc = 0x79AC;
                return;
            }
            0x79FE => {
                g.tick(8); g.a = 0x23;
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(12);
                g.pc = 0x7A13;
                if g.should_yield() { return; }
                continue;
            }
            0x7A05 => {
                g.tick(8); g.a = 0x14;
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(12); g.a = g.read8(0xCD50);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A2B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A10;
                if g.should_yield() { return; }
                continue;
            }
            0x7A10 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A1F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A13;
                if g.should_yield() { return; }
                continue;
            }
            0x7A13 => {
                g.tick(12); g.set_hl(0xC3CB);
                g.tick(16); g.push16(0x7A19); g.pc = 0x7A2E; return;
            }
            0x7A19 => {
                g.tick(12); g.set_hl(0xC46B);
                g.tick(16); g.push16(0x7A1F); g.pc = 0x7A2E; return;
            }
            0x7A1F => {
                g.tick(12); g.set_hl(0xC3F3);
                g.tick(16); g.push16(0x7A25); g.pc = 0x7A2E; return;
            }
            0x7A25 => {
                g.tick(12); g.set_hl(0xC443);
                g.tick(16); g.push16(0x7A2B); g.pc = 0x7A2E; return;
            }
            0x7A2B => {
                g.tick(12); g.set_hl(0xC41B);
                g.pc = 0x7A2E;
                if g.should_yield() { return; }
            }
            0x7A2E => {
                g.tick(12); g.a = g.read8(0xD089);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_bc(0x000D);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_bc(0x0007);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_bc(0x000D);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7A43 => {
                g.tick(12); g.set_bc(0x7C15);
                g.tick(12); g.set_de(0xCD3E);
                g.tick(12); g.set_hl(0xC300);
                g.tick(8); g.a = 0x30;
                g.tick(12); g.write8(0xD080, g.a);
                g.tick(12);
                g.pc = 0x7A71;
                if g.should_yield() { return; }
                continue;
            }
            0x7A53 => {
                g.tick(12); g.set_bc(0x7C39);
                g.tick(12); g.set_de(0xCD3F);
                g.tick(12); g.set_hl(0xC330);
                g.tick(8); g.a = 0x50;
                g.tick(12); g.write8(0xD080, g.a);
                g.tick(12);
                g.pc = 0x7A71;
                if g.should_yield() { return; }
                continue;
            }
            0x7A63 => {
                g.tick(12); g.set_bc(0x7C5D);
                g.tick(12); g.set_de(0xCD40);
                g.tick(12); g.set_hl(0xC360);
                g.tick(8); g.a = 0x70;
                g.tick(12); g.write8(0xD080, g.a);
                g.pc = 0x7A71;
                if g.should_yield() { return; }
            }
            0x7A71 => {
                g.tick(8); g.a = 0x58;
                g.tick(12); g.write8(0xD081, g.a);
                g.tick(8); g.push16(g.de());
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7A7E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A7D;
                if g.should_yield() { return; }
                continue;
            }
            0x7A7D => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x7A7E;
                if g.should_yield() { return; }
            }
            0x7A7E => {
                g.tick(12); g.a = g.read8(0xD081);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD080);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x80;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD081);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD080);
                g.tick(8); g.alu_add(0x08);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x80;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD081);
                g.tick(8); g.alu_sub(0x08);
                g.tick(12); g.write8(0xD081, g.a);
                g.tick(8); g.alu_cp(0x28);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A7E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7AA8;
                if g.should_yield() { return; }
                continue;
            }
            0x7AA8 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_cp(0x1E);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7AB0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7AAF;
                if g.should_yield() { return; }
                continue;
            }
            0x7AAF => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x7AB0;
                if g.should_yield() { return; }
            }
            0x7AB0 => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7AB2 => {
                g.tick(16); g.push16(0x7AB5); g.pc = 0x1E64; return;
            }
            0x7AB5 => {
                g.tick(16); g.push16(0x7AB8); g.pc = 0x381E; return;
            }
            0x7AB8 => {
                g.tick(8); g.a = g.read8(0xFFB5);
                g.tick(8); g.alu_and(0x01);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7ABD;
                if g.should_yield() { return; }
                continue;
            }
            0x7ABD => {
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_de(0xCD4D);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7AD3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7AC7;
                if g.should_yield() { return; }
                continue;
            }
            0x7AC7 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_de(0xCD4E);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7AD3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7ACD;
                if g.should_yield() { return; }
                continue;
            }
            0x7ACD => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.a = 0xBE;
                g.tick(16);
                g.pc = 0x2238;
                return;
            }
            0x7AD3 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7AD6;
                if g.should_yield() { return; }
                continue;
            }
            0x7AD6 => {
                g.tick(12);
                g.pc = 0x7ACD;
                if g.should_yield() { return; }
                continue;
            }
            0x7AD8 => {
                g.tick(16); g.push16(0x7ADB); g.pc = 0x0061; return;
            }
            0x7ADB => {
                g.tick(12); g.set_hl(0x4C17);
                g.tick(12); g.set_de(0x8000);
                g.tick(12); g.set_bc(0x01C0);
                g.tick(8); g.a = 0x1E;
                g.tick(16); g.push16(0x7AE9); g.pc = 0x009D; return;
            }
            0x7AE9 => {
                g.tick(12); g.set_hl(0x7C81);
                g.tick(12); g.set_de(0x9000);
                g.tick(12); g.set_bc(0x0250);
                g.tick(8); g.a = 0x0D;
                g.tick(16); g.push16(0x7AF7); g.pc = 0x009D; return;
            }
            0x7AF7 => {
                g.tick(12); g.set_hl(0x4C17);
                g.tick(12); g.set_de(0x9250);
                g.tick(12); g.set_bc(0x01C0);
                g.tick(8); g.a = 0x1E;
                g.tick(16); g.push16(0x7B05); g.pc = 0x009D; return;
            }
            0x7B05 => {
                g.tick(12); g.set_hl(0x7B25);
                g.tick(12); g.set_de(0xC3A0);
                g.tick(12); g.set_bc(0x00F0);
                g.tick(16); g.push16(0x7B11); g.pc = 0x00B1; return;
            }
            0x7B11 => {
                g.tick(16); g.push16(0x7B14); g.pc = 0x007B; return;
            }
            0x7B14 => {
                g.tick(12); g.set_hl(0xCD3E);
                g.tick(8); g.a = 0x1C;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x7B1F); g.pc = 0x7A43; return;
            }
            0x7B1F => {
                g.tick(16); g.push16(0x7B22); g.pc = 0x7A53; return;
            }
            0x7B22 => {
                g.tick(16);
                g.pc = 0x7A63;
                if g.should_yield() { return; }
                continue;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0d_7ed1(g: &mut Gb) {
    loop {
        match g.pc {
            0x7ED1 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0xFD);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7F0A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7ED8;
                if g.should_yield() { return; }
                continue;
            }
            0x7ED8 => {
                g.tick(8); g.alu_cp(0xFE);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7F0E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7EDC;
                if g.should_yield() { return; }
                continue;
            }
            0x7EDC => {
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7F12;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7EE0;
                if g.should_yield() { return; }
                continue;
            }
            0x7EE0 => {
                g.tick(8); g.b = 0x0B;
                g.tick(12); g.set_hl(0x7DFD);
                g.tick(16); g.push16(0x7EE8); g.pc = 0x3E84; return;
            }
            0x7EE8 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7EED;
                if g.should_yield() { return; }
                continue;
            }
            0x7EED => {
                g.tick(12); g.a = g.read8(0xCD05);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCD3F);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7EFC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7EF8;
                if g.should_yield() { return; }
                continue;
            }
            0x7EF8 => {
                g.tick(8); g.a = 0xFD;
                g.tick(12);
                g.pc = 0x7EFE;
                if g.should_yield() { return; }
                continue;
            }
            0x7EFC => {
                g.tick(8); g.a = 0xFA;
                g.pc = 0x7EFE;
                if g.should_yield() { return; }
            }
            0x7EFE => {
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(12); g.write8(0xCC5E, g.a);
                g.tick(16); g.push16(0x7F09); g.pc = 0x7530; return;
            }
            0x7F09 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7F0A => {
                g.tick(8); g.a = 0x2A;
                g.tick(12);
                g.pc = 0x7F14;
                if g.should_yield() { return; }
                continue;
            }
            0x7F0E => {
                g.tick(8); g.a = 0x2B;
                g.tick(12);
                g.pc = 0x7F14;
                if g.should_yield() { return; }
                continue;
            }
            0x7F12 => {
                g.tick(8); g.a = 0x2C;
                g.pc = 0x7F14;
                if g.should_yield() { return; }
            }
            0x7F14 => {
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x7F18); g.pc = 0x3C29; return;
            }
            0x7F18 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x7F1C); g.pc = 0x3F3A; return;
            }
            0x7F1C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

