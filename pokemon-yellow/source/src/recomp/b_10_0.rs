// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x10 (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_10_4000(g: &mut Gb) {
    loop {
        match g.pc {
            0x4000 => {
                g.tick(16); g.push16(0x4003); g.pc = 0x3DF2; return;
            }
            0x4003 => {
                g.tick(16); g.push16(0x4006); g.pc = 0x16DD; return;
            }
            0x4006 => {
                g.tick(16); g.push16(0x4009); g.pc = 0x231C; return;
            }
            0x4009 => {
                g.tick(12); g.a = g.read8(0xCC36);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.write8(0xCC36, g.a);
                g.tick(12); g.write8(0xCC2A, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.write8(0xFFB7, g.a);
                g.pc = 0x401D;
                if g.should_yield() { return; }
            }
            0x401D => {
                g.tick(12); g.set_hl(0x4000);
                g.tick(8); g.b = 0x05;
                g.tick(16); g.push16(0x4025); g.pc = 0x3E84; return;
            }
            0x4025 => {
                g.tick(8); g.b = 0x08;
                g.tick(16); g.push16(0x402A); g.pc = 0x3E05; return;
            }
            0x402A => {
                g.tick(12); g.set_hl(0xCC24);
                g.tick(8); g.a = 0x03;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC37, g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.a = 0x06;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x33);
                g.tick(16); g.push16(0x4040); g.pc = 0x4140; return;
            }
            0x4040 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4061;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4042;
                if g.should_yield() { return; }
                continue;
            }
            0x4042 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC37, g.a);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.write8(0xCC2A, g.a);
                g.tick(8); g.write8(0xFFB7, g.a);
                g.tick(12); g.write8(0xCD3A, g.a);
                g.tick(12); g.write8(0xCD3B, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCC36, g.a);
                g.tick(16); g.push16(0x405B); g.pc = 0x3DD8; return;
            }
            0x405B => {
                g.tick(16); g.push16(0x405E); g.pc = 0x3E03; return;
            }
            0x405E => {
                g.tick(16);
                g.pc = 0x2F66;
                return;
            }
            0x4061 => {
                g.tick(16); g.push16(0x4064); g.pc = 0x4070; return;
            }
            0x4064 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4042;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4067;
                if g.should_yield() { return; }
                continue;
            }
            0x4067 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x402A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x406A;
                if g.should_yield() { return; }
                continue;
            }
            0x406A => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4025;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x406D;
                if g.should_yield() { return; }
                continue;
            }
            0x406D => {
                g.tick(16);
                g.pc = 0x401D;
                if g.should_yield() { return; }
                continue;
            }
            0x4070 => {
                g.tick(16); g.push16(0x4073); g.pc = 0x3BD9; return;
            }
            0x4073 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC2A);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCC36);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_hl(0xD309);
                g.tick(16); g.push16(0x4093); g.pc = 0x4303; return;
            }
            0x4093 => {
                g.tick(8); g.b = 0x02;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40CD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4097;
                if g.should_yield() { return; }
                continue;
            }
            0x4097 => {
                g.tick(16); g.push16(0x409A); g.pc = 0x5086; return;
            }
            0x409A => {
                g.tick(12); g.set_hl(0xCC24);
                g.tick(8); g.a = 0x08;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x0F;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.a = 0x04;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x03;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCC37, g.a);
                g.tick(8); g.write8(0xFFB7, g.a);
                g.pc = 0x40B3;
                if g.should_yield() { return; }
            }
            0x40B3 => {
                g.tick(16); g.push16(0x40B6); g.pc = 0x3AAB; return;
            }
            0x40B6 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                g.tick(8); g.b = 0x02;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40F4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40BC;
                if g.should_yield() { return; }
                continue;
            }
            0x40BC => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4104;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40C2;
                if g.should_yield() { return; }
                continue;
            }
            0x40C2 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x410B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40C5;
                if g.should_yield() { return; }
                continue;
            }
            0x40C5 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4116;
                    return;
                }
                g.tick(8);
                g.pc = 0x40C8;
                if g.should_yield() { return; }
                continue;
            }
            0x40C8 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x411F;
                    return;
                }
                g.tick(8);
                g.pc = 0x40CB;
                if g.should_yield() { return; }
                continue;
            }
            0x40CB => {
                g.tick(8); g.b = 0x01;
                g.pc = 0x40CD;
                if g.should_yield() { return; }
            }
            0x40CD => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCC36, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCC2A, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFB7, g.a);
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xC3DC);
                g.tick(12); g.set_de(0x0014);
                g.tick(12); g.set_bc(0x7F0D);
                g.tick(16); g.push16(0x40F2); g.pc = 0x4501; return;
            }
            0x40F2 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x40F4 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xC44F);
                g.tick(12); g.set_de(0x0014);
                g.tick(12); g.set_bc(0x7F09);
                g.tick(16); g.push16(0x4101); g.pc = 0x4501; return;
            }
            0x4101 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12);
                g.pc = 0x40CD;
                if g.should_yield() { return; }
                continue;
            }
            0x4104 => {
                g.tick(16); g.push16(0x4107); g.pc = 0x4323; return;
            }
            0x4107 => {
                g.tick(8); g.b = 0x00;
                g.tick(12);
                g.pc = 0x40CD;
                if g.should_yield() { return; }
                continue;
            }
            0x410B => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(16); g.push16(0x4111); g.pc = 0x11A5; return;
            }
            0x4111 => {
                g.tick(16); g.push16(0x4114); g.pc = 0x2238; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_10_4114(g: &mut Gb) {
    loop {
        match g.pc {
            0x4114 => {
                g.tick(12);
                g.pc = 0x40B3;
                return;
            }
            0x4116 => {
                g.tick(8); g.a = 0x4A;
                g.tick(16); g.push16(0x411B); g.pc = 0x3EB4; return;
            }
            0x411B => {
                g.tick(8); g.b = 0x00;
                g.tick(12);
                g.pc = 0x40CD;
                return;
            }
            0x411F => {
                g.tick(8); g.a = g.read8(0xFFD7);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.set_hl(0x4B74);
                g.tick(8); g.b = 0x3A;
                g.tick(16); g.push16(0x4133); g.pc = 0x3E84; return;
            }
            0x4133 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x4139); g.pc = 0x16DD; return;
            }
            0x4139 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(8); g.b = 0x03;
                g.tick(12);
                g.pc = 0x40CD;
                return;
            }
            0x4140 => {
                g.tick(16); g.push16(0x4143); g.pc = 0x41C2; return;
            }
            0x4143 => {
                g.tick(16); g.push16(0x4146); g.pc = 0x427C; return;
            }
            0x4146 => {
                g.tick(16); g.push16(0x4149); g.pc = 0x3DE0; return;
            }
            0x4149 => {
                g.tick(16); g.push16(0x414C); g.pc = 0x3AAB; return;
            }
            0x414C => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x41C0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4151;
                if g.should_yield() { return; }
                continue;
            }
            0x4151 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x41BE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4156;
                if g.should_yield() { return; }
                continue;
            }
            0x4156 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4168;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x415A;
                if g.should_yield() { return; }
                continue;
            }
            0x415A => {
                g.tick(12); g.a = g.read8(0xCC36);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4143;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4161;
                if g.should_yield() { return; }
                continue;
            }
            0x4161 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC36, g.a);
                g.tick(16);
                g.pc = 0x4143;
                if g.should_yield() { return; }
                continue;
            }
            0x4168 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4185;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x416C;
                if g.should_yield() { return; }
                continue;
            }
            0x416C => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x07);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x4143;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4174;
                if g.should_yield() { return; }
                continue;
            }
            0x4174 => {
                g.tick(8); g.alu_sub(0x07);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC36);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4143;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x417E;
                if g.should_yield() { return; }
                continue;
            }
            0x417E => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC36, g.a);
                g.tick(16);
                g.pc = 0x4143;
                if g.should_yield() { return; }
                continue;
            }
            0x4185 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41A8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4189;
                if g.should_yield() { return; }
                continue;
            }
            0x4189 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x07);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x4143;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4191;
                if g.should_yield() { return; }
                continue;
            }
            0x4191 => {
                g.tick(8); g.alu_sub(0x06);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC36);
                g.tick(8); g.alu_add(0x07);
                g.tick(12); g.write8(0xCC36, g.a);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x4143;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x41A0;
                if g.should_yield() { return; }
                continue;
            }
            0x41A0 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCC36, g.a);
                g.tick(16);
                g.pc = 0x4143;
                if g.should_yield() { return; }
                continue;
            }
            0x41A8 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41BE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41AC;
                if g.should_yield() { return; }
                continue;
            }
            0x41AC => {
                g.tick(12); g.a = g.read8(0xCC36);
                g.tick(8); g.alu_sub(0x07);
                g.tick(12); g.write8(0xCC36, g.a);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x4143;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x41B7;
                if g.should_yield() { return; }
                continue;
            }
            0x41B7 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC36, g.a);
                g.tick(16);
                g.pc = 0x4143;
                if g.should_yield() { return; }
                continue;
            }
            0x41BE => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x41C0 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x41C2 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xC427);
                g.tick(8); g.a = 0x7A;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.set_hl(0xC3AE);
                g.tick(8); g.write8(g.hl(), 0x71);
                g.tick(12); g.set_hl(0xC3C2);
                g.tick(16); g.push16(0x41DA); g.pc = 0x4243; return;
            }
            0x41DA => {
                g.tick(12); g.set_hl(0xC462);
                g.tick(16); g.push16(0x41E0); g.pc = 0x4243; return;
            }
            0x41E0 => {
                g.tick(12); g.set_hl(0xD309);
                g.tick(8); g.b = 0x13;
                g.tick(16); g.push16(0x41E8); g.pc = 0x2A81; return;
            }
            0x41E8 => {
                g.tick(12); g.set_de(0xD11D);
                g.tick(12); g.set_hl(0xC3D8);
                g.tick(12); g.set_bc(0x0103);
                g.tick(16); g.push16(0x41F4); g.pc = 0x3C5B; return;
            }
            0x41F4 => {
                g.tick(12); g.set_hl(0xD2F6);
                g.tick(8); g.b = 0x13;
                g.tick(16); g.push16(0x41FC); g.pc = 0x2A81; return;
            }
            0x41FC => {
                g.tick(12); g.set_de(0xD11D);
                g.tick(12); g.set_hl(0xC414);
                g.tick(12); g.set_bc(0x0103);
                g.tick(16); g.push16(0x4208); g.pc = 0x3C5B; return;
            }
            0x4208 => {
                g.tick(12); g.set_hl(0xC3C4);
                g.tick(12); g.set_de(0x4252);
                g.tick(16); g.push16(0x4211); g.pc = 0x1723; return;
            }
            0x4211 => {
                g.tick(12); g.set_hl(0xC400);
                g.tick(12); g.set_de(0x4257);
                g.tick(16); g.push16(0x421A); g.pc = 0x1723; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_10_421a(g: &mut Gb) {
    loop {
        match g.pc {
            0x421A => {
                g.tick(12); g.set_hl(0xC3B5);
                g.tick(12); g.set_de(0x425B);
                g.tick(16); g.push16(0x4223); g.pc = 0x1723; return;
            }
            0x4223 => {
                g.tick(12); g.set_hl(0xC450);
                g.tick(12); g.set_de(0x4264);
                g.tick(16); g.push16(0x422C); g.pc = 0x1723; return;
            }
            0x422C => {
                g.tick(12); g.set_hl(0xD31B);
                g.tick(8); g.b = 0x99;
                g.pc = 0x4231;
                if g.should_yield() { return; }
            }
            0x4231 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.c = 0x08;
                g.pc = 0x4234;
                if g.should_yield() { return; }
            }
            0x4234 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_sla(g.a); g.a = v_r;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x423E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4239;
                if g.should_yield() { return; }
                continue;
            }
            0x4239 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4234;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x423C;
                if g.should_yield() { return; }
                continue;
            }
            0x423C => {
                g.tick(12);
                g.pc = 0x4231;
                if g.should_yield() { return; }
                continue;
            }
            0x423E => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4243 => {
                g.tick(8); g.c = 0x09;
                g.tick(12); g.set_de(0x0014);
                g.tick(8); g.a = 0x71;
                g.pc = 0x424A;
                if g.should_yield() { return; }
            }
            0x424A => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_xor(0x01);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x424A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4251;
                if g.should_yield() { return; }
                continue;
            }
            0x4251 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x427C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xC3CC);
                g.tick(12); g.set_bc(0x0E0A);
                g.tick(16); g.push16(0x4288); g.pc = 0x1692; return;
            }
            0x4288 => {
                g.tick(12); g.set_hl(0xC3DD);
                g.tick(12); g.a = g.read8(0xCC36);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.d = 0x07;
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x07);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x429F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x429A;
                if g.should_yield() { return; }
                continue;
            }
            0x429A => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC28, g.a);
                g.pc = 0x429F;
                if g.should_yield() { return; }
            }
            0x429F => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_de(0xFFEC);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12); g.set_de(0xD11D);
                g.tick(12); g.set_bc(0x8103);
                g.tick(16); g.push16(0x42B6); g.pc = 0x3C5B; return;
            }
            0x42B6 => {
                g.tick(12); g.set_de(0x0014);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD2F6);
                g.tick(16); g.push16(0x42C2); g.pc = 0x4303; return;
            }
            0x42C2 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.a = 0x7F;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42C9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42C7;
                if g.should_yield() { return; }
                continue;
            }
            0x42C7 => {
                g.tick(8); g.a = 0x72;
                g.pc = 0x42C9;
                if g.should_yield() { return; }
            }
            0x42C9 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD309);
                g.tick(16); g.push16(0x42D1); g.pc = 0x4303; return;
            }
            0x42D1 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42E3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42D3;
                if g.should_yield() { return; }
                continue;
            }
            0x42D3 => {
                g.tick(12); g.set_de(0x42D8);
                g.tick(12);
                g.pc = 0x42E9;
                if g.should_yield() { return; }
                continue;
            }
            0x42E3 => {
                g.tick(16); g.push16(0x42E6); g.pc = 0x5086; return;
            }
            0x42E6 => {
                g.tick(16); g.push16(0x42E9); g.pc = 0x2E93; return;
            }
            0x42E9 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(16); g.push16(0x42EE); g.pc = 0x1723; return;
            }
            0x42EE => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0028);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x429F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42FB;
                if g.should_yield() { return; }
                continue;
            }
            0x42FB => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x4302); g.pc = 0x3DDB; return;
            }
            0x4302 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4303 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x02;
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x430F); g.pc = 0x3EB4; return;
            }
            0x430F => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4312 => {
                g.tick(16); g.push16(0x4315); g.pc = 0x3DD8; return;
            }
            0x4315 => {
                g.tick(16); g.push16(0x4318); g.pc = 0x16DD; return;
            }
            0x4318 => {
                g.tick(16); g.push16(0x431B); g.pc = 0x231C; return;
            }
            0x431B => {
                g.tick(12); g.set_hl(0x4000);
                g.tick(8); g.b = 0x05;
                g.tick(16); g.push16(0x4323); g.pc = 0x3E84; return;
            }
            0x4323 => {
                g.tick(12); g.set_hl(0xD72B);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x33;
                g.tick(8); g.write8(0xFF24, g.a);
                g.tick(8); g.a = g.read8(0xFFD7);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(16); g.push16(0x4335); g.pc = 0x3DF2; return;
            }
            0x4335 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x4341); g.pc = 0x3E05; return;
            }
            0x4341 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x4348); g.pc = 0x439C; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_10_4348(g: &mut Gb) {
    loop {
        match g.pc {
            0x4348 => {
                if g.flag_c() {
                    g.tick(16); g.push16(0x434B); g.pc = 0x44AE; return;
                }
                g.tick(12);
                g.pc = 0x434B;
                if g.should_yield() { return; }
                continue;
            }
            0x434B => {
                g.tick(16); g.push16(0x434E); g.pc = 0x381E; return;
            }
            0x434E => {
                g.tick(8); g.a = g.read8(0xFFB5);
                g.tick(8); g.alu_and(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x434B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4354;
                if g.should_yield() { return; }
                continue;
            }
            0x4354 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(16); g.push16(0x435A); g.pc = 0x3DF2; return;
            }
            0x435A => {
                g.tick(16); g.push16(0x435D); g.pc = 0x16DD; return;
            }
            0x435D => {
                g.tick(16); g.push16(0x4360); g.pc = 0x3E03; return;
            }
            0x4360 => {
                g.tick(16); g.push16(0x4363); g.pc = 0x36A3; return;
            }
            0x4363 => {
                g.tick(16); g.push16(0x4366); g.pc = 0x3DE0; return;
            }
            0x4366 => {
                g.tick(12); g.set_hl(0xD72B);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x77;
                g.tick(8); g.write8(0xFF24, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x439C => {
                g.tick(16); g.push16(0x439F); g.pc = 0x16DD; return;
            }
            0x439F => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_de(0x0001);
                g.tick(12); g.set_bc(0x6414);
                g.tick(16); g.push16(0x43AB); g.pc = 0x4501; return;
            }
            0x43AB => {
                g.tick(12); g.set_hl(0xC4F4);
                g.tick(8); g.b = 0x6F;
                g.tick(16); g.push16(0x43B3); g.pc = 0x4501; return;
            }
            0x43B3 => {
                g.tick(12); g.set_hl(0xC3B4);
                g.tick(12); g.set_de(0x0014);
                g.tick(12); g.set_bc(0x6610);
                g.tick(16); g.push16(0x43BF); g.pc = 0x4501; return;
            }
            0x43BF => {
                g.tick(12); g.set_hl(0xC3C7);
                g.tick(8); g.b = 0x67;
                g.tick(16); g.push16(0x43C7); g.pc = 0x4501; return;
            }
            0x43C7 => {
                g.tick(8); g.a = 0x63;
                g.tick(12); g.write8(0xC3A0, g.a);
                g.tick(8); g.a = 0x65;
                g.tick(12); g.write8(0xC3B3, g.a);
                g.tick(8); g.a = 0x6C;
                g.tick(12); g.write8(0xC4F4, g.a);
                g.tick(8); g.a = 0x6E;
                g.tick(12); g.write8(0xC507, g.a);
                g.tick(12); g.set_hl(0xC454);
                g.tick(12); g.set_de(0x4387);
                g.tick(16); g.push16(0x43E4); g.pc = 0x1723; return;
            }
            0x43E4 => {
                g.tick(12); g.set_hl(0xC421);
                g.tick(12); g.set_de(0x4370);
                g.tick(16); g.push16(0x43ED); g.pc = 0x1723; return;
            }
            0x43ED => {
                g.tick(16); g.push16(0x43F0); g.pc = 0x2E93; return;
            }
            0x43F0 => {
                g.tick(12); g.set_hl(0xC3D1);
                g.tick(16); g.push16(0x43F6); g.pc = 0x1723; return;
            }
            0x43F6 => {
                g.tick(12); g.set_hl(0x450B);
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(12); g.set_hl(0xC3F9);
                g.tick(16); g.push16(0x440B); g.pc = 0x1723; return;
            }
            0x440B => {
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(8); g.push16(g.de());
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x4415); g.pc = 0x509D; return;
            }
            0x4415 => {
                g.tick(12); g.set_hl(0xC442);
                g.tick(8); g.a = 0x74;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0xF2;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.set_de(0xD11D);
                g.tick(12); g.set_bc(0x8103);
                g.tick(16); g.push16(0x4427); g.pc = 0x3C5B; return;
            }
            0x4427 => {
                g.tick(12); g.set_hl(0xD2F6);
                g.tick(16); g.push16(0x442D); g.pc = 0x4303; return;
            }
            0x442D => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x443F); g.pc = 0x3DDB; return;
            }
            0x443F => {
                g.tick(16); g.push16(0x4442); g.pc = 0x3DE0; return;
            }
            0x4442 => {
                g.tick(16); g.push16(0x4445); g.pc = 0x132F; return;
            }
            0x4445 => {
                g.tick(12); g.set_hl(0xC3B5);
                g.tick(16); g.push16(0x444B); g.pc = 0x1144; return;
            }
            0x444B => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(16); g.push16(0x4451); g.pc = 0x118B; return;
            }
            0x4451 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4458;
                if g.should_yield() { return; }
                continue;
            }
            0x4458 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(12); g.set_hl(0xC424);
                g.tick(12); g.set_bc(0x0102);
                g.tick(16); g.push16(0x4463); g.pc = 0x3C5B; return;
            }
            0x4463 => {
                g.tick(8); g.a = 0x60;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.set_hl(0xC427);
                g.tick(12); g.set_bc(0x8102);
                g.tick(16); g.push16(0x4471); g.pc = 0x3C5B; return;
            }
            0x4471 => {
                g.tick(8); g.a = 0x61;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0xFF8B);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_de(0xFF8B);
                g.tick(12); g.set_hl(0xC44B);
                g.tick(12); g.set_bc(0x0205);
                g.tick(16); g.push16(0x4490); g.pc = 0x3C5B; return;
            }
            0x4490 => {
                g.tick(12); g.set_hl(0xC44E);
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(8); g.alu_sub(0x0A);
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(8); g.alu_sbc(0x00);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x449F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x449D;
                if g.should_yield() { return; }
                continue;
            }
            0x449D => {
                g.tick(8); g.write8(g.hl(), 0xF6);
                g.pc = 0x449F;
                if g.should_yield() { return; }
            }
            0x449F => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.write8(g.hl(), 0xF2);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x44AE => {
                g.tick(12); g.set_bc(0xC47D);
                g.pc = 0x44B1;
                if g.should_yield() { return; }
            }
            0x44B1 => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFFF9, g.a);
                g.tick(16); g.push16(0x44B8); g.pc = 0x1919; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_10_44b8(g: &mut Gb) {
    loop {
        match g.pc {
            0x44B8 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFF9, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x44BC => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_de(0x0014);
                g.tick(12); g.set_bc(0x660D);
                g.tick(16); g.push16(0x44C8); g.pc = 0x4501; return;
            }
            0x44C8 => {
                g.tick(12); g.set_hl(0xC3B3);
                g.tick(8); g.b = 0x67;
                g.tick(16); g.push16(0x44D0); g.pc = 0x4501; return;
            }
            0x44D0 => {
                g.tick(12); g.set_hl(0xC4A4);
                g.tick(12); g.set_de(0x0001);
                g.tick(12); g.set_bc(0x6F14);
                g.tick(16); g.push16(0x44DC); g.pc = 0x4501; return;
            }
            0x44DC => {
                g.tick(8); g.a = 0x6C;
                g.tick(12); g.write8(0xC4A4, g.a);
                g.tick(8); g.a = 0x6E;
                g.tick(12); g.write8(0xC4B7, g.a);
                g.tick(12); g.a = g.read8(0xCAF5);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xCAF6);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.set_bc(0xC3B5);
                g.tick(8); g.a = g.read8(0xFFFA);
                g.tick(8);
                g.a = g.a | 0x08;
                g.tick(8); g.write8(0xFFFA, g.a);
                g.tick(16); g.push16(0x44FA); g.pc = 0x44B1; return;
            }
            0x44FA => {
                g.tick(8); g.a = g.read8(0xFFFA);
                g.tick(8);
                g.a = g.a & 0xF7;
                g.tick(8); g.write8(0xFFFA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4501 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.pc = 0x4503;
                if g.should_yield() { return; }
            }
            0x4503 => {
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4503;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4508;
                if g.should_yield() { return; }
                continue;
            }
            0x4508 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5086 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.c = 0x00;
                g.tick(12); g.set_hl(0x50B1);
                g.pc = 0x5091;
                if g.should_yield() { return; }
            }
            0x5091 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5091;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5096;
                if g.should_yield() { return; }
                continue;
            }
            0x5096 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x509D => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0x50B1);
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x516F => {
                g.tick(12); g.a = g.read8(0xCD50);
                g.tick(8); g.alu_and(0x0F);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x51E5);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(12); g.set_hl(0x8F80);
                g.tick(12); g.set_bc(0x1004);
                g.tick(16); g.push16(0x518B); g.pc = 0x15FE; return;
            }
            0x518B => {
                g.tick(12); g.a = g.read8(0xCFCA);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(12); g.a = g.read8(0xD735);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                g.tick(12); g.set_hl(0xC38F);
                g.tick(12); g.set_de(0xC39F);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51A7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51A1;
                if g.should_yield() { return; }
                continue;
            }
            0x51A1 => {
                g.tick(12); g.set_hl(0xC37F);
                g.tick(12); g.set_de(0xC38F);
                g.pc = 0x51A7;
                if g.should_yield() { return; }
            }
            0x51A7 => {
                g.tick(12); g.set_bc(0x0090);
                g.pc = 0x51AA;
                if g.should_yield() { return; }
            }
            0x51AA => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51AA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51B3;
                if g.should_yield() { return; }
                continue;
            }
            0x51B3 => {
                g.tick(12); g.set_hl(0xC104);
                g.tick(12); g.a = g.read8(0xCD4F);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_add(0x08);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_de(0x51DD);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x51CD); g.pc = 0x3A84; return;
            }
            0x51CD => {
                g.tick(8); g.c = 0x3C;
                g.tick(16); g.push16(0x51D2); g.pc = 0x372F; return;
            }
            0x51D2 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16); g.push16(0x51D9); g.pc = 0x1E64; return;
            }
            0x51D9 => {
                g.tick(16); g.push16(0x51DC); g.pc = 0x231C; return;
            }
            0x51DC => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x53E5 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(12); g.write8(0xCD5E, g.a);
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(12); g.write8(0xCD5F, g.a);
                g.tick(12); g.set_de(0x543D);
                g.tick(12);
                g.pc = 0x5405;
                if g.should_yield() { return; }
                continue;
            }
            0x53F6 => {
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(12); g.write8(0xCD5E, g.a);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(12); g.write8(0xCD5F, g.a);
                g.tick(12); g.set_de(0x544E);
                g.pc = 0x5405;
                if g.should_yield() { return; }
            }
            0x5405 => {
                g.tick(12); g.a = g.read8(0xD354);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.alu_and(0x30);
                g.tick(12); g.write8(0xD354, g.a);
                g.tick(8); g.a = g.read8(0xFFAF);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = g.read8(0xFFAE);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFAF, g.a);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(8); g.push16(g.de());
                g.pc = 0x541A;
                if g.should_yield() { return; }
            }
            0x541A => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5432;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5420;
                if g.should_yield() { return; }
                continue;
            }
            0x5420 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0x5464);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.set_de(0x541A);
                g.tick(8); g.push16(g.de());
                g.tick(4); g.pc = g.hl(); return;
            }
            0x5432 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFAF, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD354, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5486 => {
                g.tick(8); g.c = 0x64;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x548B => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x5492); g.pc = 0x3DDB; return;
            }
            0x5492 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5496 => {
                g.tick(8); g.c = 0x50;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x549B => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x0168);
                g.tick(8); g.a = 0x7F;
                g.tick(16);
                g.pc = 0x166E;
                return;
            }
            0x54A6 => {
                g.tick(16); g.push16(0x54A9); g.pc = 0x549B; return;
            }
            0x54A9 => {
                g.tick(16); g.push16(0x54AC); g.pc = 0x0061; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_10_54ac(g: &mut Gb) {
    loop {
        match g.pc {
            0x54AC => {
                g.tick(12); g.set_hl(0x6A68);
                g.tick(12); g.set_de(0x9310);
                g.tick(12); g.set_bc(0x0310);
                g.tick(8); g.a = 0x0E;
                g.tick(16); g.push16(0x54BA); g.pc = 0x009D; return;
            }
            0x54BA => {
                g.tick(12); g.set_hl(0x6D78);
                g.tick(12); g.set_de(0x87C0);
                g.tick(12); g.set_bc(0x0040);
                g.tick(8); g.a = 0x0E;
                g.tick(16); g.push16(0x54C8); g.pc = 0x009D; return;
            }
            0x54C8 => {
                g.tick(12); g.set_hl(0x9800);
                g.tick(12); g.set_bc(0x0800);
                g.tick(8); g.a = 0x7F;
                g.tick(16); g.push16(0x54D3); g.pc = 0x166E; return;
            }
            0x54D3 => {
                g.tick(16); g.push16(0x54D6); g.pc = 0x0082; return;
            }
            0x54D6 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xCF1A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = 0xE4;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54EA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54E8;
                if g.should_yield() { return; }
                continue;
            }
            0x54E8 => {
                g.tick(8); g.a = 0xF0;
                g.pc = 0x54EA;
                if g.should_yield() { return; }
            }
            0x54EA => {
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(16); g.push16(0x54EF); g.pc = 0x3040; return;
            }
            0x54EF => {
                g.tick(16); g.push16(0x54F2); g.pc = 0x007B; return;
            }
            0x54F2 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x54FE); g.pc = 0x2E93; return;
            }
            0x54FE => {
                g.tick(12); g.set_hl(0xCD6D);
                g.tick(12); g.set_de(0xCF4A);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x550A); g.pc = 0x00B1; return;
            }
            0x550A => {
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16);
                g.pc = 0x2E93;
                return;
            }
            0x5513 => {
                g.tick(8); g.a = 0xD0;
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x551A); g.pc = 0x3061; return;
            }
            0x551A => {
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x57F9);
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x5522 => {
                g.tick(12); g.set_hl(0xD157);
                g.tick(12); g.set_de(0xCEE9);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x552E); g.pc = 0x00B1; return;
            }
            0x552E => {
                g.tick(12); g.set_hl(0xD886);
                g.tick(12); g.set_de(0xD157);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x553A); g.pc = 0x00B1; return;
            }
            0x553A => {
                g.tick(12); g.set_hl(0xCEE9);
                g.tick(12); g.set_de(0xD886);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x5546 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x554A); g.pc = 0x1E6F; return;
            }
            0x554A => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5550 => {
                g.tick(8); g.a = 0xAB;
                g.tick(8); g.write8(0xFF40, g.a);
                g.tick(8); g.a = 0x50;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(8); g.a = 0x86;
                g.tick(8); g.write8(0xFF4B, g.a);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xC3A4);
                g.tick(12); g.set_bc(0x060A);
                g.tick(16); g.push16(0x556A); g.pc = 0x16F0; return;
            }
            0x556A => {
                g.tick(16); g.push16(0x556D); g.pc = 0x5BE6; return;
            }
            0x556D => {
                g.tick(8); g.b = 0x98;
                g.tick(16); g.push16(0x5572); g.pc = 0x16A4; return;
            }
            0x5572 => {
                g.tick(16); g.push16(0x5575); g.pc = 0x16DD; return;
            }
            0x5575 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(16); g.push16(0x557B); g.pc = 0x58B9; return;
            }
            0x557B => {
                g.tick(8); g.a = 0x7E;
                g.pc = 0x557D;
                if g.should_yield() { return; }
            }
            0x557D => {
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x5581); g.pc = 0x1E64; return;
            }
            0x5581 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFF4B, g.a);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x557D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x558B;
                if g.should_yield() { return; }
                continue;
            }
            0x558B => {
                g.tick(16); g.push16(0x558E); g.pc = 0x5496; return;
            }
            0x558E => {
                g.tick(8); g.a = 0xAD;
                g.tick(16); g.push16(0x5593); g.pc = 0x598B; return;
            }
            0x5593 => {
                g.tick(8); g.a = 0xAA;
                g.tick(16); g.push16(0x5598); g.pc = 0x598B; return;
            }
            0x5598 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(16); g.push16(0x559E); g.pc = 0x118B; return;
            }
            0x559E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x55A2 => {
                g.tick(16); g.push16(0x55A5); g.pc = 0x549B; return;
            }
            0x55A5 => {
                g.tick(8); g.b = 0x98;
                g.tick(16); g.push16(0x55AA); g.pc = 0x16A4; return;
            }
            0x55AA => {
                g.tick(8); g.b = 0x08;
                g.tick(16); g.push16(0x55AF); g.pc = 0x3E05; return;
            }
            0x55AF => {
                g.tick(12); g.set_hl(0x9C8C);
                g.tick(16); g.push16(0x55B5); g.pc = 0x57C0; return;
            }
            0x55B5 => {
                g.tick(8); g.a = 0xA0;
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(16); g.push16(0x55BC); g.pc = 0x1E64; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_10_55bc(g: &mut Gb) {
    loop {
        match g.pc {
            0x55BC => {
                g.tick(8); g.a = 0x8B;
                g.tick(8); g.write8(0xFF40, g.a);
                g.tick(12); g.set_hl(0xC3CE);
                g.tick(8); g.b = 0x07;
                g.tick(16); g.push16(0x55C8); g.pc = 0x59FB; return;
            }
            0x55C8 => {
                g.tick(16); g.push16(0x55CB); g.pc = 0x548B; return;
            }
            0x55CB => {
                g.tick(8); g.a = 0x8D;
                g.tick(16); g.push16(0x55D0); g.pc = 0x2238; return;
            }
            0x55D0 => {
                g.tick(8); g.c = 0x14;
                g.pc = 0x55D2;
                if g.should_yield() { return; }
            }
            0x55D2 => {
                g.tick(8); g.a = g.read8(0xFFAE);
                g.tick(8); g.alu_add(0x04);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55D2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55DB;
                if g.should_yield() { return; }
                continue;
            }
            0x55DB => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x55DC => {
                g.tick(8); g.a = 0xAB;
                g.tick(16); g.push16(0x55E1); g.pc = 0x598B; return;
            }
            0x55E1 => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x55E6); g.pc = 0x372F; return;
            }
            0x55E6 => {
                g.tick(8); g.a = 0xE4;
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(16); g.push16(0x55ED); g.pc = 0x3040; return;
            }
            0x55ED => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x2060);
                g.pc = 0x55F4;
                if g.should_yield() { return; }
            }
            0x55F4 => {
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_de(0x563B);
                g.tick(16); g.push16(0x55FC); g.pc = 0x3A84; return;
            }
            0x55FC => {
                g.tick(12); g.a = g.read8(0xD09E);
                g.tick(8); g.alu_xor(0x01);
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(8); g.alu_add(0x7E);
                g.tick(12); g.set_hl(0xC302);
                g.tick(12); g.set_de(0x0004);
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.pc = 0x560D;
                if g.should_yield() { return; }
            }
            0x560D => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x560D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5612;
                if g.should_yield() { return; }
                continue;
            }
            0x5612 => {
                g.tick(16); g.push16(0x5615); g.pc = 0x3DDB; return;
            }
            0x5615 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_cp(0xA0);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5625;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x561E;
                if g.should_yield() { return; }
                continue;
            }
            0x561E => {
                g.tick(8); g.a = 0x8C;
                g.tick(16); g.push16(0x5623); g.pc = 0x2238; return;
            }
            0x5623 => {
                g.tick(12);
                g.pc = 0x55F4;
                if g.should_yield() { return; }
                continue;
            }
            0x5625 => {
                g.tick(16); g.push16(0x5628); g.pc = 0x0082; return;
            }
            0x5628 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x562F); g.pc = 0x16DD; return;
            }
            0x562F => {
                g.tick(8); g.b = 0x98;
                g.tick(16); g.push16(0x5634); g.pc = 0x16A4; return;
            }
            0x5634 => {
                g.tick(16); g.push16(0x5637); g.pc = 0x3DDB; return;
            }
            0x5637 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5643 => {
                g.tick(8); g.a = 0xAC;
                g.tick(16); g.push16(0x5648); g.pc = 0x598B; return;
            }
            0x5648 => {
                g.tick(16); g.push16(0x564B); g.pc = 0x58DD; return;
            }
            0x564B => {
                g.tick(12); g.set_hl(0xC46C);
                g.tick(12); g.set_bc(0x060A);
                g.tick(16); g.push16(0x5654); g.pc = 0x16F0; return;
            }
            0x5654 => {
                g.tick(16); g.push16(0x5657); g.pc = 0x5C24; return;
            }
            0x5657 => {
                g.tick(16); g.push16(0x565A); g.pc = 0x548B; return;
            }
            0x565A => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(16); g.push16(0x5664); g.pc = 0x58B9; return;
            }
            0x5664 => {
                g.tick(8); g.a = 0xAD;
                g.tick(16); g.push16(0x5669); g.pc = 0x598B; return;
            }
            0x5669 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(16); g.push16(0x5673); g.pc = 0x118B; return;
            }
            0x5673 => {
                g.tick(16); g.push16(0x5676); g.pc = 0x5486; return;
            }
            0x5676 => {
                g.tick(12); g.set_hl(0xC46C);
                g.tick(12); g.set_bc(0x080C);
                g.tick(16); g.push16(0x567F); g.pc = 0x1692; return;
            }
            0x567F => {
                g.tick(16);
                g.pc = 0x5961;
                return;
            }
            0x5682 => {
                g.tick(16); g.push16(0x5685); g.pc = 0x5720; return;
            }
            0x5685 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(8); g.a = 0xE4;
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(16); g.push16(0x5691); g.pc = 0x3040; return;
            }
            0x5691 => {
                g.tick(8); g.a = 0x54;
                g.tick(12); g.write8(0xD080, g.a);
                g.tick(8); g.a = 0x1C;
                g.tick(12); g.write8(0xD081, g.a);
                g.tick(12); g.a = g.read8(0xCD5E);
                g.tick(12); g.write8(0xCD5D, g.a);
                g.tick(16); g.push16(0x56A4); g.pc = 0x581A; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_10_56a4(g: &mut Gb) {
    loop {
        match g.pc {
            0x56A4 => {
                g.tick(16); g.push16(0x56A7); g.pc = 0x5741; return;
            }
            0x56A7 => {
                g.tick(16); g.push16(0x56AA); g.pc = 0x548B; return;
            }
            0x56AA => {
                g.tick(16); g.push16(0x56AD); g.pc = 0x57B1; return;
            }
            0x56AD => {
                g.tick(12); g.set_hl(0x9C8C);
                g.tick(16); g.push16(0x56B3); g.pc = 0x57C0; return;
            }
            0x56B3 => {
                g.tick(8); g.b = 0x06;
                g.tick(16); g.push16(0x56B8); g.pc = 0x57D7; return;
            }
            0x56B8 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x56BF); g.pc = 0x57B1; return;
            }
            0x56BF => {
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x56C4); g.pc = 0x57D7; return;
            }
            0x56C4 => {
                g.tick(16); g.push16(0x56C7); g.pc = 0x576F; return;
            }
            0x56C7 => {
                g.tick(8); g.b = 0x06;
                g.tick(16); g.push16(0x56CC); g.pc = 0x57D7; return;
            }
            0x56CC => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x56D2); g.pc = 0x583A; return;
            }
            0x56D2 => {
                g.tick(16);
                g.pc = 0x0082;
                return;
            }
            0x56D5 => {
                g.tick(16); g.push16(0x56D8); g.pc = 0x5720; return;
            }
            0x56D8 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(8); g.a = 0x64;
                g.tick(12); g.write8(0xD080, g.a);
                g.tick(8); g.a = 0x44;
                g.tick(12); g.write8(0xD081, g.a);
                g.tick(12); g.a = g.read8(0xCD5F);
                g.tick(12); g.write8(0xCD5D, g.a);
                g.tick(16); g.push16(0x56EF); g.pc = 0x581A; return;
            }
            0x56EF => {
                g.tick(16); g.push16(0x56F2); g.pc = 0x576F; return;
            }
            0x56F2 => {
                g.tick(16); g.push16(0x56F5); g.pc = 0x548B; return;
            }
            0x56F5 => {
                g.tick(16); g.push16(0x56F8); g.pc = 0x57B1; return;
            }
            0x56F8 => {
                g.tick(12); g.set_hl(0x9C94);
                g.tick(16); g.push16(0x56FE); g.pc = 0x57C0; return;
            }
            0x56FE => {
                g.tick(16); g.push16(0x5701); g.pc = 0x583A; return;
            }
            0x5701 => {
                g.tick(8); g.b = 0x06;
                g.tick(16); g.push16(0x5706); g.pc = 0x57D7; return;
            }
            0x5706 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x570D); g.pc = 0x57B1; return;
            }
            0x570D => {
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x5712); g.pc = 0x57D7; return;
            }
            0x5712 => {
                g.tick(16); g.push16(0x5715); g.pc = 0x5741; return;
            }
            0x5715 => {
                g.tick(8); g.b = 0x06;
                g.tick(16); g.push16(0x571A); g.pc = 0x57D7; return;
            }
            0x571A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16);
                g.pc = 0x0082;
                return;
            }
            0x5720 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x5727); g.pc = 0x16DD; return;
            }
            0x5727 => {
                g.tick(8); g.b = 0x08;
                g.tick(16); g.push16(0x572C); g.pc = 0x3E05; return;
            }
            0x572C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x5732); g.pc = 0x5513; return;
            }
            0x5732 => {
                g.tick(16); g.push16(0x5735); g.pc = 0x1E64; return;
            }
            0x5735 => {
                g.tick(8); g.a = 0xAB;
                g.tick(8); g.write8(0xFF40, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(8); g.a = 0x90;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5741 => {
                g.tick(16); g.push16(0x5744); g.pc = 0x549B; return;
            }
            0x5744 => {
                g.tick(12); g.set_hl(0xC3FB);
                g.tick(8); g.a = 0x5D;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x5E;
                g.tick(8); g.c = 0x08;
                g.pc = 0x574E;
                if g.should_yield() { return; }
            }
            0x574E => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x574E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5752;
                if g.should_yield() { return; }
                continue;
            }
            0x5752 => {
                g.tick(12); g.set_hl(0xC3E1);
                g.tick(8); g.b = 0x06;
                g.tick(16); g.push16(0x575A); g.pc = 0x59FB; return;
            }
            0x575A => {
                g.tick(12); g.set_hl(0xC494);
                g.tick(12); g.set_bc(0x0207);
                g.tick(16); g.push16(0x5763); g.pc = 0x16F0; return;
            }
            0x5763 => {
                g.tick(12); g.set_hl(0xC4BD);
                g.tick(12); g.set_de(0xD157);
                g.tick(16); g.push16(0x576C); g.pc = 0x1723; return;
            }
            0x576C => {
                g.tick(16);
                g.pc = 0x1E64;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

