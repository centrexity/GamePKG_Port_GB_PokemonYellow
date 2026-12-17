// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x1D (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_1d_405c(g: &mut Gb) {
    loop {
        match g.pc {
            0x405C => {
                g.tick(12); g.set_hl(0x5FAA);
                g.tick(8); g.b = 0x00;
                g.pc = 0x4061;
                if g.should_yield() { return; }
            }
            0x4061 => {
                g.tick(12); g.set_de(0x0003);
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(16); g.push16(0x406A); g.pc = 0x3DA9; return;
            }
            0x406A => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x406B;
                if g.should_yield() { return; }
                continue;
            }
            0x406B => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD6EF);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(8); g.b = 0x02;
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x4078); g.pc = 0x3EB4; return;
            }
            0x4078 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4061;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4084;
                if g.should_yield() { return; }
                continue;
            }
            0x4084 => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(16); g.push16(0x408A); g.pc = 0x40A8; return;
            }
            0x408A => {
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4061;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x408D;
                if g.should_yield() { return; }
                continue;
            }
            0x408D => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4061;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4095;
                if g.should_yield() { return; }
                continue;
            }
            0x4095 => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(16); g.push16(0x409B); g.pc = 0x40A8; return;
            }
            0x409B => {
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4061;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x409E;
                if g.should_yield() { return; }
                continue;
            }
            0x409E => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_add(0x05);
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4061;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40A6;
                if g.should_yield() { return; }
                continue;
            }
            0x40A6 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x40A8 => {
                g.tick(8); g.alu_sub(0x05);
                g.tick(8); g.alu_cp(0xF0);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x40AD;
                if g.should_yield() { return; }
                continue;
            }
            0x40AD => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x40AF => {
                g.tick(16); g.push16(0x40B2); g.pc = 0x1EB6; return;
            }
            0x40B2 => {
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x40BC); g.pc = 0x3EB4; return;
            }
            0x40BC => {
                g.tick(8); g.a = 0x0A;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x40C6); g.pc = 0x3EB4; return;
            }
            0x40C6 => {
                g.tick(8); g.a = 0x07;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x40D0); g.pc = 0x3EB4; return;
            }
            0x40D0 => {
                g.tick(16); g.push16(0x40D3); g.pc = 0x1E8F; return;
            }
            0x40D3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x40E0 => {
                g.tick(12); g.set_hl(0x40FC);
                g.tick(12); g.set_de(0x410A);
                g.tick(16); g.push16(0x40E9); g.pc = 0x311B; return;
            }
            0x40E9 => {
                g.tick(16); g.push16(0x40EC); g.pc = 0x3C29; return;
            }
            0x40EC => {
                g.tick(12); g.set_hl(0x4245);
                g.tick(12); g.set_de(0x411E);
                g.tick(12); g.a = g.read8(0xD5FA);
                g.tick(16); g.push16(0x40F8); g.pc = 0x30FC; return;
            }
            0x40F8 => {
                g.tick(12); g.write8(0xD5FA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4113 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xD5FA, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x41D2 => {
                g.tick(8); g.a = 0x0C;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x41D9); g.pc = 0x2817; return;
            }
            0x41D9 => {
                g.tick(12); g.set_hl(0xD750);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(12); g.set_bc(0xE301);
                g.tick(16); g.push16(0x41E4); g.pc = 0x3E3F; return;
            }
            0x41E4 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x41F4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41E6;
                if g.should_yield() { return; }
                continue;
            }
            0x41E6 => {
                g.tick(8); g.a = 0x0D;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x41ED); g.pc = 0x2817; return;
            }
            0x41ED => {
                g.tick(12); g.set_hl(0xD750);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x41FB;
                if g.should_yield() { return; }
                continue;
            }
            0x41F4 => {
                g.tick(8); g.a = 0x0E;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x41FB); g.pc = 0x2817; return;
            }
            0x41FB => {
                g.tick(12); g.set_hl(0xD355);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD729);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD750);
                g.tick(8); g.alu_or(0xFC);
                g.tick(12); g.write8(0xD750, g.a);
                g.tick(12); g.a = g.read8(0xD751);
                g.tick(8); g.alu_or(0x03);
                g.tick(12); g.write8(0xD751, g.a);
                g.tick(8); g.a = 0x24;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x421F); g.pc = 0x3EB4; return;
            }
            0x421F => {
                g.tick(12); g.set_hl(0xD7EA);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x4113;
                if g.should_yield() { return; }
                continue;
            }
            0x42A7 => {
                g.tick(12); g.a = g.read8(0xD750);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42DD;
                    return;
                }
                g.tick(8);
                g.pc = 0x42AE;
                if g.should_yield() { return; }
                continue;
            }
            0x42AE => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42BA;
                    return;
                }
                g.tick(8);
                g.pc = 0x42B2;
                if g.should_yield() { return; }
                continue;
            }
            0x42B2 => {
                if g.flag_z() {
                    g.tick(16); g.push16(0x42B5); g.pc = 0x41D2; return;
                }
                g.tick(12);
                g.pc = 0x42B5;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1d_42b5(g: &mut Gb) {
    loop {
        match g.pc {
            0x42B5 => {
                g.tick(16); g.push16(0x42B8); g.pc = 0x2FDE; return;
            }
            0x42B8 => {
                g.tick(12);
                g.pc = 0x4308;
                if g.should_yield() { return; }
                continue;
            }
            0x42BA => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_hl(0x4316);
                g.tick(16); g.push16(0x42C5); g.pc = 0x3C36; return;
            }
            0x42C5 => {
                g.tick(16); g.push16(0x42C8); g.pc = 0x1EB6; return;
            }
            0x42C8 => {
                g.tick(8); g.a = 0x31;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x42D2); g.pc = 0x3EB4; return;
            }
            0x42D2 => {
                g.tick(16); g.push16(0x42D5); g.pc = 0x231C; return;
            }
            0x42D5 => {
                g.tick(16); g.push16(0x42D8); g.pc = 0x3DDB; return;
            }
            0x42D8 => {
                g.tick(16); g.push16(0x42DB); g.pc = 0x1E8F; return;
            }
            0x42DB => {
                g.tick(12);
                g.pc = 0x4308;
                if g.should_yield() { return; }
                continue;
            }
            0x42DD => {
                g.tick(12); g.set_hl(0x430B);
                g.tick(16); g.push16(0x42E3); g.pc = 0x3C36; return;
            }
            0x42E3 => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x4310);
                g.tick(12); g.set_de(0x4310);
                g.tick(16); g.push16(0x42F3); g.pc = 0x32F0; return;
            }
            0x42F3 => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x42FB); g.pc = 0x3306; return;
            }
            0x42FB => {
                g.tick(16); g.push16(0x42FE); g.pc = 0x3273; return;
            }
            0x42FE => {
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xD05B, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD5FA, g.a);
                g.pc = 0x4308;
                if g.should_yield() { return; }
            }
            0x4308 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4331 => {
                g.tick(12); g.set_hl(0x4245);
                g.tick(16); g.push16(0x4337); g.pc = 0x3168; return;
            }
            0x4337 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x434A => {
                g.tick(12); g.set_hl(0x4251);
                g.tick(16); g.push16(0x4350); g.pc = 0x3168; return;
            }
            0x4350 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4363 => {
                g.tick(12); g.set_hl(0x425D);
                g.tick(16); g.push16(0x4369); g.pc = 0x3168; return;
            }
            0x4369 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x437C => {
                g.tick(12); g.set_hl(0x4269);
                g.tick(16); g.push16(0x4382); g.pc = 0x3168; return;
            }
            0x4382 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4395 => {
                g.tick(12); g.set_hl(0x4275);
                g.tick(16); g.push16(0x439B); g.pc = 0x3168; return;
            }
            0x439B => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x43AE => {
                g.tick(12); g.set_hl(0x4281);
                g.tick(16); g.push16(0x43B4); g.pc = 0x3168; return;
            }
            0x43B4 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x43C7 => {
                g.tick(12); g.set_hl(0x428D);
                g.tick(16); g.push16(0x43CD); g.pc = 0x3168; return;
            }
            0x43CD => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x43E0 => {
                g.tick(12); g.set_hl(0x4299);
                g.tick(16); g.push16(0x43E6); g.pc = 0x3168; return;
            }
            0x43E6 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x43F9 => {
                g.tick(12); g.a = g.read8(0xD750);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4408;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4400;
                if g.should_yield() { return; }
                continue;
            }
            0x4400 => {
                g.tick(12); g.set_hl(0x4411);
                g.tick(16); g.push16(0x4406); g.pc = 0x3C36; return;
            }
            0x4402 => {
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(16); g.push16(0x4406); g.pc = 0x3C36; return;
            }
            0x4406 => {
                g.tick(12);
                g.pc = 0x440E;
                return;
            }
            0x4408 => {
                g.tick(12); g.set_hl(0x4416);
                g.tick(16); g.push16(0x440E); g.pc = 0x3C36; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1d_440e(g: &mut Gb) {
    loop {
        match g.pc {
            0x440E => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x44EA => {
                g.tick(16); g.push16(0x44ED); g.pc = 0x3C29; return;
            }
            0x44ED => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF0C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4549 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x464F => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF0C, g.a);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x465C => {
                g.tick(12); g.set_hl(0x46BD);
                g.tick(16); g.push16(0x4662); g.pc = 0x3C36; return;
            }
            0x4662 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.write8(0xCC36, g.a);
                g.pc = 0x4669;
                if g.should_yield() { return; }
            }
            0x4669 => {
                g.tick(12); g.set_hl(0x46C2);
                g.tick(16); g.push16(0x466F); g.pc = 0x3C36; return;
            }
            0x466F => {
                g.tick(12); g.set_hl(0x46B3);
                g.tick(16); g.push16(0x4675); g.pc = 0x293D; return;
            }
            0x4675 => {
                g.tick(12); g.set_hl(0xCF7A);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xCF8A, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xCF8B, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF92, g.a);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xCF93, g.a);
                g.tick(16); g.push16(0x468F); g.pc = 0x2AE0; return;
            }
            0x468F => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x46A6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4691;
                if g.should_yield() { return; }
                continue;
            }
            0x4691 => {
                g.tick(12); g.set_hl(0x46CC);
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_sub(0x15);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(16); g.push16(0x46A4); g.pc = 0x3C36; return;
            }
            0x46A4 => {
                g.tick(12);
                g.pc = 0x4669;
                if g.should_yield() { return; }
                continue;
            }
            0x46A6 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC36, g.a);
                g.tick(12); g.set_hl(0x46C7);
                g.tick(16); g.push16(0x46B0); g.pc = 0x3C36; return;
            }
            0x46B0 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4726 => {
                g.tick(12); g.set_hl(0x47DE);
                g.tick(16); g.push16(0x472C); g.pc = 0x3C36; return;
            }
            0x472C => {
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x4734); g.pc = 0x3010; return;
            }
            0x4734 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.write8(0xCC2A, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCC29, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCC28, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xCC24, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC25, g.a);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC3DC);
                g.tick(12); g.set_bc(0x080C);
                g.tick(16); g.push16(0x475D); g.pc = 0x16F0; return;
            }
            0x475D => {
                g.tick(16); g.push16(0x4760); g.pc = 0x231C; return;
            }
            0x4760 => {
                g.tick(12); g.set_hl(0xC406);
                g.tick(12); g.set_de(0x47E3);
                g.tick(16); g.push16(0x4769); g.pc = 0x1723; return;
            }
            0x4769 => {
                g.tick(12); g.set_hl(0xC421);
                g.tick(12); g.set_de(0x4808);
                g.tick(16); g.push16(0x4772); g.pc = 0x1723; return;
            }
            0x4772 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x477A); g.pc = 0x3AAB; return;
            }
            0x477A => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x47D8;
                    return;
                }
                g.tick(8);
                g.pc = 0x477E;
                if g.should_yield() { return; }
                continue;
            }
            0x477E => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x47D8;
                    return;
                }
                g.tick(8);
                g.pc = 0x4785;
                if g.should_yield() { return; }
                continue;
            }
            0x4785 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF9F, g.a);
                g.tick(8); g.write8(0xFFA1, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFFA0, g.a);
                g.tick(16); g.push16(0x4791); g.pc = 0x35C3; return;
            }
            0x4791 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4799;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4793;
                if g.should_yield() { return; }
                continue;
            }
            0x4793 => {
                g.tick(12); g.set_hl(0x4818);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x4799 => {
                g.tick(16); g.push16(0x479C); g.pc = 0x482C; return;
            }
            0x479C => {
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.c = 0x01;
                g.tick(16); g.push16(0x47A4); g.pc = 0x3E3F; return;
            }
            0x47A4 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x47D2;
                    return;
                }
                g.tick(8);
                g.pc = 0x47A6;
                if g.should_yield() { return; }
                continue;
            }
            0x47A6 => {
                g.tick(8); g.b = 0x3C;
                g.pc = 0x47A8;
                if g.should_yield() { return; }
            }
            0x47A8 => {
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x47AD); g.pc = 0x372F; return;
            }
            0x47AD => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.a = 0xA8;
                g.tick(16); g.push16(0x47B3); g.pc = 0x2238; return;
            }
            0x47B3 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x47A8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x47B7;
                if g.should_yield() { return; }
                continue;
            }
            0x47B7 => {
                g.tick(12); g.set_hl(0x481D);
                g.tick(16); g.push16(0x47BD); g.pc = 0x3C36; return;
            }
            0x47BD => {
                g.tick(12); g.set_hl(0xFFDE);
                g.tick(12); g.set_de(0xD348);
                g.tick(8); g.c = 0x03;
                g.tick(8); g.a = 0x0C;
                g.tick(16); g.push16(0x47CA); g.pc = 0x3EB4; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1d_47ca(g: &mut Gb) {
    loop {
        match g.pc {
            0x47CA => {
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16);
                g.pc = 0x3010;
                return;
            }
            0x47D2 => {
                g.tick(12); g.set_hl(0x4822);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x47D8 => {
                g.tick(12); g.set_hl(0x4827);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x482C => {
                g.tick(12); g.set_hl(0x4845);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFFDC, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFFDD, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFFDE, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x485D => {
                g.tick(16); g.push16(0x4860); g.pc = 0x3C29; return;
            }
            0x4860 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x48A8 => {
                g.tick(16); g.push16(0x48AB); g.pc = 0x2156; return;
            }
            0x48AB => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x48C5 => {
                g.tick(12); g.set_hl(0x4F12);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x48CD); g.pc = 0x3E84; return;
            }
            0x48CD => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x490E => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x491C => {
                g.tick(12); g.a = g.read8(0xD78D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x497D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4923;
                if g.should_yield() { return; }
                continue;
            }
            0x4923 => {
                g.tick(8); g.b = 0x40;
                g.tick(16); g.push16(0x4928); g.pc = 0x3422; return;
            }
            0x4928 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x494B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x492A;
                if g.should_yield() { return; }
                continue;
            }
            0x492A => {
                g.tick(12); g.a = g.read8(0xD78D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4962;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4931;
                if g.should_yield() { return; }
                continue;
            }
            0x4931 => {
                g.tick(12); g.set_hl(0x498E);
                g.tick(16); g.push16(0x4937); g.pc = 0x3C36; return;
            }
            0x4937 => {
                g.tick(16); g.push16(0x493A); g.pc = 0x35EF; return;
            }
            0x493A => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0x4998);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4946;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4943;
                if g.should_yield() { return; }
                continue;
            }
            0x4943 => {
                g.tick(12); g.set_hl(0x4993);
                g.pc = 0x4946;
                if g.should_yield() { return; }
            }
            0x4946 => {
                g.tick(16); g.push16(0x4949); g.pc = 0x3C36; return;
            }
            0x4949 => {
                g.tick(12);
                g.pc = 0x498B;
                if g.should_yield() { return; }
                continue;
            }
            0x494B => {
                g.tick(12); g.set_hl(0x499D);
                g.tick(16); g.push16(0x4951); g.pc = 0x3C36; return;
            }
            0x4951 => {
                g.tick(8); g.a = 0x40;
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(8); g.b = 0x05;
                g.tick(12); g.set_hl(0x7DBB);
                g.tick(16); g.push16(0x495D); g.pc = 0x3E84; return;
            }
            0x495D => {
                g.tick(12); g.set_hl(0xD78D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.pc = 0x4962;
                if g.should_yield() { return; }
            }
            0x4962 => {
                g.tick(12); g.set_hl(0x49A7);
                g.tick(16); g.push16(0x4968); g.pc = 0x3C36; return;
            }
            0x4968 => {
                g.tick(12); g.set_bc(0xC701);
                g.tick(16); g.push16(0x496E); g.pc = 0x3E3F; return;
            }
            0x496E => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4985;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4970;
                if g.should_yield() { return; }
                continue;
            }
            0x4970 => {
                g.tick(12); g.set_hl(0x49AC);
                g.tick(16); g.push16(0x4976); g.pc = 0x3C36; return;
            }
            0x4976 => {
                g.tick(12); g.set_hl(0xD78D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x498B;
                if g.should_yield() { return; }
                continue;
            }
            0x497D => {
                g.tick(12); g.set_hl(0x49B2);
                g.tick(16); g.push16(0x4983); g.pc = 0x3C36; return;
            }
            0x4983 => {
                g.tick(12);
                g.pc = 0x498B;
                if g.should_yield() { return; }
                continue;
            }
            0x4985 => {
                g.tick(12); g.set_hl(0x49B7);
                g.tick(16); g.push16(0x498B); g.pc = 0x3C36; return;
            }
            0x498B => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4A62 => {
                g.tick(16); g.push16(0x4A65); g.pc = 0x3C29; return;
            }
            0x4A65 => {
                g.tick(12); g.set_hl(0x4A6F);
                g.tick(12); g.a = g.read8(0xD61E);
                g.tick(16); g.push16(0x4A6E); g.pc = 0x3D93; return;
            }
            0x4A6E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1d_4a7d(g: &mut Gb) {
    loop {
        match g.pc {
            0x4A7D => {
                g.tick(12); g.set_hl(0x4AB7);
                g.tick(16); g.push16(0x4A83); g.pc = 0x34BC; return;
            }
            0x4A83 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4A84;
                if g.should_yield() { return; }
                continue;
            }
            0x4A84 => {
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4A8B); g.pc = 0x2817; return;
            }
            0x4A8B => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0x0C;
                g.tick(12); g.write8(0xC109, g.a);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4AA5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A9F;
                if g.should_yield() { return; }
                continue;
            }
            0x4A9F => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD61E, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4AA5 => {
                g.tick(8); g.a = 0x10;
                g.tick(8); g.c = 0x01;
                g.tick(16); g.push16(0x4AAC); g.pc = 0x4B3F; return;
            }
            0x4AAC => {
                g.tick(8); g.a = 0xF0;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD61E, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4ABC => {
                g.tick(16); g.push16(0x4ABF); g.pc = 0x4B50; return;
            }
            0x4ABF => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4AC0;
                if g.should_yield() { return; }
                continue;
            }
            0x4AC0 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(16); g.push16(0x4AC9); g.pc = 0x231C; return;
            }
            0x4AC9 => {
                g.tick(8); g.a = 0x04;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4AD0); g.pc = 0x2817; return;
            }
            0x4AD0 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4AD6 => {
                g.tick(16); g.push16(0x4AD9); g.pc = 0x4B50; return;
            }
            0x4AD9 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4ADA;
                if g.should_yield() { return; }
                continue;
            }
            0x4ADA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD61E, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4AE4 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(12); g.set_hl(0xD78F);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B1B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4AF2;
                if g.should_yield() { return; }
                continue;
            }
            0x4AF2 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x4AF7); g.pc = 0x231C; return;
            }
            0x4AF7 => {
                g.tick(8); g.a = 0xF0;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x06;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4B03); g.pc = 0x2817; return;
            }
            0x4B03 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xDA46, g.a);
                g.tick(12); g.write8(0xD70C, g.a);
                g.tick(12); g.write8(0xD70C, g.a);
                g.tick(8); g.a = 0x80;
                g.tick(8); g.c = 0x03;
                g.tick(16); g.push16(0x4B14); g.pc = 0x4B3F; return;
            }
            0x4B14 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD61E, g.a);
                g.tick(12);
                g.pc = 0x4B22;
                if g.should_yield() { return; }
                continue;
            }
            0x4B1B => {
                g.tick(8); g.a = 0x05;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4B22); g.pc = 0x2817; return;
            }
            0x4B22 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B23 => {
                g.tick(16); g.push16(0x4B26); g.pc = 0x4B50; return;
            }
            0x4B26 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4B27;
                if g.should_yield() { return; }
                continue;
            }
            0x4B27 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD61E, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B31 => {
                g.tick(16); g.push16(0x4B34); g.pc = 0x4B50; return;
            }
            0x4B34 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4B35;
                if g.should_yield() { return; }
                continue;
            }
            0x4B35 => {
                g.tick(16); g.push16(0x4B38); g.pc = 0x3DDB; return;
            }
            0x4B38 => {
                g.tick(12); g.a = g.read8(0xCF0D);
                g.tick(12); g.write8(0xD61E, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B3F => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x4B4D); g.pc = 0x166E; return;
            }
            0x4B4D => {
                g.tick(16);
                g.pc = 0x3415;
                return;
            }
            0x4B50 => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B67 => {
                g.tick(12); g.set_hl(0x5F77);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x4B6F); g.pc = 0x3E84; return;
            }
            0x4B6F => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4B77 => {
                g.tick(16); g.push16(0x4B7A); g.pc = 0x35EF; return;
            }
            0x4B7A => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B9F;
                    return;
                }
                g.tick(8);
                g.pc = 0x4B80;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1d_4b80(g: &mut Gb) {
    loop {
        match g.pc {
            0x4B80 => {
                g.tick(12); g.set_hl(0x4BBE);
                g.tick(16); g.push16(0x4B86); g.pc = 0x3C36; return;
            }
            0x4B86 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC109, g.a);
                g.tick(8); g.a = 0x80;
                g.tick(8); g.c = 0x03;
                g.tick(16); g.push16(0x4B91); g.pc = 0x4B3F; return;
            }
            0x4B91 => {
                g.tick(12); g.set_hl(0xD78F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xCF0D, g.a);
                g.tick(12);
                g.pc = 0x4BB6;
                if g.should_yield() { return; }
                continue;
            }
            0x4B9F => {
                g.tick(12); g.set_hl(0x4BC3);
                g.tick(16); g.push16(0x4BA5); g.pc = 0x3C36; return;
            }
            0x4BA5 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xC109, g.a);
                g.tick(8); g.a = 0x40;
                g.tick(8); g.c = 0x01;
                g.tick(16); g.push16(0x4BB1); g.pc = 0x4B3F; return;
            }
            0x4BB1 => {
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xCF0D, g.a);
                g.pc = 0x4BB6;
                if g.should_yield() { return; }
            }
            0x4BB6 => {
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xD61E, g.a);
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4BCE => {
                g.tick(12); g.set_hl(0x603E);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x4BD6); g.pc = 0x3E84; return;
            }
            0x4BD6 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4BE5 => {
                g.tick(16); g.push16(0x4BE8); g.pc = 0x4BFB; return;
            }
            0x4BE8 => {
                g.tick(16); g.push16(0x4BEB); g.pc = 0x3C29; return;
            }
            0x4BEB => {
                g.tick(12); g.set_hl(0x4C93);
                g.tick(12); g.set_de(0x4C2A);
                g.tick(12); g.a = g.read8(0xD65A);
                g.tick(16); g.push16(0x4BF7); g.pc = 0x30FC; return;
            }
            0x4BF7 => {
                g.tick(12); g.write8(0xD65A, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4BFB => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4C03;
                if g.should_yield() { return; }
                continue;
            }
            0x4C03 => {
                g.tick(12); g.set_hl(0x4C0D);
                g.tick(12); g.set_de(0x4C1A);
                g.tick(16); g.push16(0x4C0C); g.pc = 0x311B; return;
            }
            0x4C0C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C1F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xD65A, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C3F => {
                g.tick(8); g.a = 0x09;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4C46); g.pc = 0x2817; return;
            }
            0x4C46 => {
                g.tick(12); g.set_hl(0xD791);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(12); g.set_bc(0xCE01);
                g.tick(16); g.push16(0x4C51); g.pc = 0x3E3F; return;
            }
            0x4C51 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4C61;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C53;
                if g.should_yield() { return; }
                continue;
            }
            0x4C53 => {
                g.tick(8); g.a = 0x0A;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4C5A); g.pc = 0x2817; return;
            }
            0x4C5A => {
                g.tick(12); g.set_hl(0xD791);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x4C68;
                if g.should_yield() { return; }
                continue;
            }
            0x4C61 => {
                g.tick(8); g.a = 0x0B;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4C68); g.pc = 0x2817; return;
            }
            0x4C68 => {
                g.tick(12); g.set_hl(0xD355);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x10; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD729);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x10; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD791);
                g.tick(8); g.alu_or(0xFC);
                g.tick(12); g.write8(0xD791, g.a);
                g.tick(16);
                g.pc = 0x4C1F;
                if g.should_yield() { return; }
                continue;
            }
            0x4CDD => {
                g.tick(12); g.a = g.read8(0xD791);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CF8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CE4;
                if g.should_yield() { return; }
                continue;
            }
            0x4CE4 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CF0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CE8;
                if g.should_yield() { return; }
                continue;
            }
            0x4CE8 => {
                if g.flag_z() {
                    g.tick(16); g.push16(0x4CEB); g.pc = 0x4C3F; return;
                }
                g.tick(12);
                g.pc = 0x4CEB;
                if g.should_yield() { return; }
                continue;
            }
            0x4CEB => {
                g.tick(16); g.push16(0x4CEE); g.pc = 0x2FDE; return;
            }
            0x4CEE => {
                g.tick(12);
                g.pc = 0x4D26;
                return;
            }
            0x4CF0 => {
                g.tick(12); g.set_hl(0x4D33);
                g.tick(16); g.push16(0x4CF6); g.pc = 0x3C36; return;
            }
            0x4CF6 => {
                g.tick(12);
                g.pc = 0x4D26;
                return;
            }
            0x4CF8 => {
                g.tick(12); g.set_hl(0x4D29);
                g.tick(16); g.push16(0x4CFE); g.pc = 0x3C36; return;
            }
            0x4CFE => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x4D2E);
                g.tick(12); g.set_de(0x4D2E);
                g.tick(16); g.push16(0x4D0E); g.pc = 0x32F0; return;
            }
            0x4D0E => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x4D16); g.pc = 0x3306; return;
            }
            0x4D16 => {
                g.tick(16); g.push16(0x4D19); g.pc = 0x3273; return;
            }
            0x4D19 => {
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD05B, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD65A, g.a);
                g.pc = 0x4D26;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1d_4d26(g: &mut Gb) {
    loop {
        match g.pc {
            0x4D26 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4D4D => {
                g.tick(12); g.set_hl(0x4C93);
                g.tick(16); g.push16(0x4D53); g.pc = 0x3168; return;
            }
            0x4D53 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4D66 => {
                g.tick(12); g.set_hl(0x4C9F);
                g.tick(16); g.push16(0x4D6C); g.pc = 0x3168; return;
            }
            0x4D6C => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4D7F => {
                g.tick(12); g.set_hl(0x4CAB);
                g.tick(16); g.push16(0x4D85); g.pc = 0x3168; return;
            }
            0x4D85 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4D98 => {
                g.tick(12); g.set_hl(0x4CB7);
                g.tick(16); g.push16(0x4D9E); g.pc = 0x3168; return;
            }
            0x4D9E => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4DB1 => {
                g.tick(12); g.set_hl(0x4CC3);
                g.tick(16); g.push16(0x4DB7); g.pc = 0x3168; return;
            }
            0x4DB7 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4DCA => {
                g.tick(12); g.set_hl(0x4CCF);
                g.tick(16); g.push16(0x4DD0); g.pc = 0x3168; return;
            }
            0x4DD0 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4DE3 => {
                g.tick(12); g.a = g.read8(0xD791);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                g.tick(12); g.set_hl(0x4DFB);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DF0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DED;
                if g.should_yield() { return; }
                continue;
            }
            0x4DED => {
                g.tick(12); g.set_hl(0x4DF6);
                g.pc = 0x4DF0;
                if g.should_yield() { return; }
            }
            0x4DF0 => {
                g.tick(16); g.push16(0x4DF3); g.pc = 0x3C36; return;
            }
            0x4DF3 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4E8B => {
                g.tick(16); g.push16(0x4E8E); g.pc = 0x3C29; return;
            }
            0x4E8E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4EF2 => {
                g.tick(16); g.push16(0x4EF5); g.pc = 0x4F01; return;
            }
            0x4EF5 => {
                g.tick(16); g.push16(0x4EF8); g.pc = 0x3C29; return;
            }
            0x4EF8 => {
                g.tick(12); g.set_hl(0x4F53);
                g.tick(12); g.a = g.read8(0xD65D);
                g.tick(16);
                g.pc = 0x3D93;
                return;
            }
            0x4F01 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(8); g.push16(g.hl());
                if !g.flag_z() {
                    g.tick(16); g.push16(0x4F0C); g.pc = 0x4F1A; return;
                }
                g.tick(12);
                g.pc = 0x4F0C;
                if g.should_yield() { return; }
                continue;
            }
            0x4F0C => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x4F14); g.pc = 0x3EF0; return;
                }
                g.tick(12);
                g.pc = 0x4F14;
                if g.should_yield() { return; }
                continue;
            }
            0x4F14 => {
                g.tick(12); g.set_hl(0xD79A);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F1A => {
                g.tick(12); g.set_hl(0x4F23);
                g.tick(12); g.set_de(0x4F33);
                g.tick(16);
                g.pc = 0x311B;
                return;
            }
            0x4F3A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xD65D, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(12); g.write8(0xDA37, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F48 => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(12); g.write8(0xCC55, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F4E => {
                g.tick(8); g.a = 0x10;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x4F5B => {
                g.tick(12); g.a = g.read8(0xDA37);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4F60;
                if g.should_yield() { return; }
                continue;
            }
            0x4F60 => {
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F78;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F66;
                if g.should_yield() { return; }
                continue;
            }
            0x4F66 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(12); g.set_hl(0x4F97);
                g.tick(8); g.b = 0x00;
                g.tick(16); g.push16(0x4F73); g.pc = 0x4FA3; return;
            }
            0x4F73 => {
                g.tick(12); g.set_de(0x4F94);
                g.tick(12);
                g.pc = 0x4F88;
                if g.should_yield() { return; }
                continue;
            }
            0x4F78 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(12); g.set_hl(0x4F9E);
                g.tick(8); g.b = 0x0C;
                g.tick(16); g.push16(0x4F85); g.pc = 0x4FA3; return;
            }
            0x4F85 => {
                g.tick(12); g.set_de(0x4F9C);
                g.pc = 0x4F88;
                if g.should_yield() { return; }
            }
            0x4F88 => {
                g.tick(16); g.push16(0x4F8B); g.pc = 0x363D; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1d_4f8b(g: &mut Gb) {
    loop {
        match g.pc {
            0x4F8B => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD65D, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4FA3 => {
                g.tick(12); g.a = g.read8(0xD471);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4FA9;
                if g.should_yield() { return; }
                continue;
            }
            0x4FA9 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0x4B4D);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x4FB3); g.pc = 0x3E84; return;
            }
            0x4FB3 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4FB8;
                if g.should_yield() { return; }
                continue;
            }
            0x4FB8 => {
                g.tick(16); g.push16(0x4FBB); g.pc = 0x159B; return;
            }
            0x4FBB => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4FBC => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4FC2;
                if g.should_yield() { return; }
                continue;
            }
            0x4FC2 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.a = g.read8(0xDA37);
                g.tick(12); g.write8(0xCC55, g.a);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16);
                g.pc = 0x2817;
                return;
            }
            0x4FD1 => {
                g.tick(16); g.push16(0x4FD4); g.pc = 0x53E9; return;
            }
            0x4FD4 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4F3A;
                    return;
                }
                g.tick(12);
                g.pc = 0x4FDC;
                if g.should_yield() { return; }
                continue;
            }
            0x4FDC => {
                g.tick(12); g.a = g.read8(0xCC55);
                g.tick(8); g.alu_sub(0x02);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x02;
                g.tick(12); g.set_hl(0xD79B);
                g.tick(16); g.push16(0x4FEA); g.pc = 0x4F4E; return;
            }
            0x4FEA => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x500D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FEE;
                if g.should_yield() { return; }
                continue;
            }
            0x4FEE => {
                g.tick(12); g.a = g.read8(0xCC55);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x500D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FF5;
                if g.should_yield() { return; }
                continue;
            }
            0x4FF5 => {
                g.tick(8); g.c = 0x1E;
                g.tick(16); g.push16(0x4FFA); g.pc = 0x372F; return;
            }
            0x4FFA => {
                g.tick(16); g.push16(0x4FFD); g.pc = 0x5023; return;
            }
            0x4FFD => {
                g.tick(16); g.push16(0x5000); g.pc = 0x5041; return;
            }
            0x5000 => {
                g.tick(16); g.push16(0x5003); g.pc = 0x373E; return;
            }
            0x5003 => {
                g.tick(8); g.a = 0xAD;
                g.tick(16); g.push16(0x5008); g.pc = 0x2238; return;
            }
            0x5008 => {
                g.tick(16); g.push16(0x500B); g.pc = 0x373E; return;
            }
            0x500B => {
                g.tick(12);
                g.pc = 0x5013;
                if g.should_yield() { return; }
                continue;
            }
            0x500D => {
                g.tick(16); g.push16(0x5010); g.pc = 0x5023; return;
            }
            0x5010 => {
                g.tick(16); g.push16(0x5013); g.pc = 0x5041; return;
            }
            0x5013 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xDA37, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD65D, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5023 => {
                g.tick(12); g.a = g.read8(0xCC55);
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(12); g.set_hl(0xD799);
                g.tick(16); g.push16(0x5031); g.pc = 0x4F4E; return;
            }
            0x5031 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5041 => {
                g.tick(12); g.a = g.read8(0xCC55);
                g.tick(8); g.alu_sub(0x02);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(12); g.set_hl(0xD79B);
                g.tick(16); g.push16(0x504F); g.pc = 0x4F4E; return;
            }
            0x504F => {
                g.tick(16); g.push16(0x5052); g.pc = 0x3EF0; return;
            }
            0x5052 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5053 => {
                g.tick(16); g.push16(0x5056); g.pc = 0x53E9; return;
            }
            0x5056 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4F3A;
                    return;
                }
                g.tick(12);
                g.pc = 0x505E;
                if g.should_yield() { return; }
                continue;
            }
            0x505E => {
                g.tick(8); g.a = 0xF0;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.pc = 0x5063;
                if g.should_yield() { return; }
            }
            0x5063 => {
                g.tick(8); g.a = 0x0A;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x506A); g.pc = 0x2817; return;
            }
            0x506A => {
                g.tick(12); g.set_hl(0xD799);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(12); g.set_bc(0xEE01);
                g.tick(16); g.push16(0x5075); g.pc = 0x3E3F; return;
            }
            0x5075 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5085;
                    return;
                }
                g.tick(8);
                g.pc = 0x5077;
                if g.should_yield() { return; }
                continue;
            }
            0x5077 => {
                g.tick(8); g.a = 0x0B;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x507E); g.pc = 0x2817; return;
            }
            0x507E => {
                g.tick(12); g.set_hl(0xD799);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x508C;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

