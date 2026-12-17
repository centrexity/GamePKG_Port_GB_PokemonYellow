// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x0F (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_0f_4017(g: &mut Gb) {
    loop {
        match g.pc {
            0x4017 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(8); g.c = 0x0F;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(8); g.d = 0x17;
                g.tick(4); g.a = g.read8(g.de());
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4056;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4024;
                if g.should_yield() { return; }
                continue;
            }
            0x4024 => {
                g.tick(8); g.sp = g.sp.wrapping_add(1);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.write8(g.hl(), 0x37);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.sp = g.sp.wrapping_sub(1);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.a = 0x3F;
                g.tick(8); g.push16(0x4030); g.pc = 0x0038; return;
            }
            0x4030 => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.op_rlca();
                g.tick(12); g.write8(0x1D10, (g.sp & 0xFF) as u8); g.write8(0x1D11, (g.sp >> 8) as u8);
                g.tick(8); g.e = 0x2C;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4086;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4039;
                if g.should_yield() { return; }
                continue;
            }
            0x4039 => {
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.tick(8); g.push16(0x403B); g.pc = 0x0038; return;
            }
            0x403B => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.op_rlca();
                g.tick(12); g.write8(0x1110, (g.sp & 0xFF) as u8); g.write8(0x1111, (g.sp >> 8) as u8);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(8); g.e = 0x27;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x406E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4045;
                if g.should_yield() { return; }
                continue;
            }
            0x4045 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4065;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x404A;
                if g.should_yield() { return; }
                continue;
            }
            0x404A => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(0x404C); g.pc = 0x0038; return;
            }
            0x404C => {
                g.tick(16); g.push16(0x404F); g.pc = 0x6E18; return;
            }
            0x404F => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x4057); g.pc = 0x3010; return;
            }
            0x4056 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4079;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4058;
                if g.should_yield() { return; }
                continue;
            }
            0x4057 => {
                g.tick(12); g.set_hl(0xC405);
                g.tick(12); g.set_bc(0x0307);
                g.tick(16); g.push16(0x4060); g.pc = 0x1692; return;
            }
            0x4058 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(16); g.push16(0x405C); g.pc = 0x0701; return;
                }
                g.tick(12);
                g.pc = 0x405C;
                if g.should_yield() { return; }
                continue;
            }
            0x405C => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(16); g.push16(0x4060); g.pc = 0x1692; return;
            }
            0x4060 => {
                g.tick(16); g.push16(0x4063); g.pc = 0x0061; return;
            }
            0x4063 => {
                g.tick(16); g.push16(0x4066); g.pc = 0x3683; return;
            }
            0x4065 => {
                g.tick(8); g.write8(g.hl(), 0xCD);
                g.pc = 0x4067;
                return;
            }
            0x4066 => {
                g.tick(16); g.push16(0x4069); g.pc = 0x6FE4; return;
            }
            0x4069 => {
                g.tick(12); g.set_hl(0x9800);
                g.tick(12); g.set_bc(0x0400);
                g.pc = 0x406F;
                if g.should_yield() { return; }
            }
            0x406E => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.pc = 0x406F;
                if g.should_yield() { return; }
            }
            0x406F => {
                g.tick(8); g.a = 0x7F;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x406F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4077;
                if g.should_yield() { return; }
                continue;
            }
            0x4077 => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_de(0x9800);
                g.tick(8); g.b = 0x12;
                g.pc = 0x407F;
                if g.should_yield() { return; }
            }
            0x4079 => {
                g.tick(16);
                g.pc = 0x0011;
                return;
            }
            0x407F => {
                g.tick(8); g.c = 0x14;
                g.pc = 0x4081;
                if g.should_yield() { return; }
            }
            0x4081 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4081;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4087;
                if g.should_yield() { return; }
                continue;
            }
            0x4086 => {
                g.tick(12); g.a = g.read8(0x0C3E);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x408E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x408D;
                if g.should_yield() { return; }
                continue;
            }
            0x4087 => {
                g.tick(8); g.a = 0x0C;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x408E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x408D;
                if g.should_yield() { return; }
                continue;
            }
            0x408D => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x408E;
                if g.should_yield() { return; }
            }
            0x408E => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x407F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4091;
                if g.should_yield() { return; }
                continue;
            }
            0x4091 => {
                g.tick(16); g.push16(0x4094); g.pc = 0x007B; return;
            }
            0x4094 => {
                g.tick(8); g.a = 0x90;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(8); g.write8(0xFF4A, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(8); g.write8(0xFFAF, g.a);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16); g.push16(0x40A6); g.pc = 0x3DDB; return;
            }
            0x40A6 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.b = 0x70;
                g.tick(8); g.c = 0x90;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(16); g.push16(0x40B3); g.pc = 0x1E64; return;
            }
            0x40B3 => {
                g.tick(8); g.a = 0xE4;
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x40BE); g.pc = 0x3021; return;
            }
            0x40BE => {
                g.tick(16); g.push16(0x40C1); g.pc = 0x3040; return;
            }
            0x40C1 => {
                g.tick(16); g.push16(0x40C4); g.pc = 0x3061; return;
            }
            0x40C4 => {
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(8); g.l = 0x40;
                g.tick(16); g.push16(0x40CA); g.pc = 0x4119; return;
            }
            0x40CA => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.h = 0x00;
                g.tick(8); g.l = 0x60;
                g.tick(16); g.push16(0x40D3); g.pc = 0x4119; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_40d1(g: &mut Gb) {
    loop {
        match g.pc {
            0x40D1 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.pc = 0x40D3;
                if g.should_yield() { return; }
            }
            0x40D3 => {
                g.tick(16); g.push16(0x40D6); g.pc = 0x4108; return;
            }
            0x40D6 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.pc = 0x40DB;
                if g.should_yield() { return; }
            }
            0x40DB => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40C4;
                    return;
                }
                g.tick(8);
                g.pc = 0x40DD;
                if g.should_yield() { return; }
                continue;
            }
            0x40DD => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.a = 0x31;
                g.tick(8); g.write8(0xFFE1, g.a);
                g.tick(12); g.set_hl(0xC405);
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x40ED); g.pc = 0x3EB4; return;
            }
            0x40ED => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(8); g.write8(0xFF4A, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x40F8); g.pc = 0x3DDB; return;
            }
            0x40F8 => {
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x40FD); g.pc = 0x3E05; return;
            }
            0x40FD => {
                g.tick(16); g.push16(0x4100); g.pc = 0x008D; return;
            }
            0x4100 => {
                g.tick(12); g.set_hl(0x4000);
                g.tick(8); g.b = 0x3D;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x4108 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xC301);
                g.tick(8); g.c = 0x15;
                g.tick(12); g.set_de(0x0004);
                g.pc = 0x4111;
                if g.should_yield() { return; }
            }
            0x4111 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4111;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4117;
                if g.should_yield() { return; }
                continue;
            }
            0x4117 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4119 => {
                g.tick(8); g.a = g.read8(0xFF44);
                g.tick(4); let v_t = g.l; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4119;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x411E;
                if g.should_yield() { return; }
                continue;
            }
            0x411E => {
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.write8(0xFF43, g.a);
                g.pc = 0x4121;
                if g.should_yield() { return; }
            }
            0x4121 => {
                g.tick(8); g.a = g.read8(0xFF44);
                g.tick(4); let v_t = g.h; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4121;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4126;
                if g.should_yield() { return; }
                continue;
            }
            0x4126 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4127 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD057, g.a);
                g.tick(12); g.write8(0xCCF5, g.a);
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD11C, g.a);
                g.tick(12); g.set_hl(0xD8A4);
                g.tick(12); g.set_bc(0x002B);
                g.tick(8); g.d = 0x03;
                g.pc = 0x413D;
                if g.should_yield() { return; }
            }
            0x413D => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4145;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4142;
                if g.should_yield() { return; }
                continue;
            }
            0x4142 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12);
                g.pc = 0x413D;
                if g.should_yield() { return; }
                continue;
            }
            0x4145 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xCC3E, g.a);
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(16); g.push16(0x4150); g.pc = 0x498F; return;
                }
                g.tick(12);
                g.pc = 0x4150;
                if g.should_yield() { return; }
                continue;
            }
            0x4150 => {
                g.tick(8); g.c = 0x28;
                g.tick(16); g.push16(0x4155); g.pc = 0x372F; return;
            }
            0x4155 => {
                g.tick(16); g.push16(0x4158); g.pc = 0x370F; return;
            }
            0x4158 => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x416D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4160;
                if g.should_yield() { return; }
                continue;
            }
            0x4160 => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x416D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4165;
                if g.should_yield() { return; }
                continue;
            }
            0x4165 => {
                g.tick(16); g.push16(0x4168); g.pc = 0x4AE8; return;
            }
            0x4168 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x489C;
                    return;
                }
                g.tick(12);
                g.pc = 0x416D;
                if g.should_yield() { return; }
                continue;
            }
            0x416D => {
                g.tick(16); g.push16(0x4170); g.pc = 0x371B; return;
            }
            0x4170 => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x41C3;
                    return;
                }
                g.tick(12);
                g.pc = 0x4177;
                if g.should_yield() { return; }
                continue;
            }
            0x4177 => {
                g.tick(16); g.push16(0x417A); g.pc = 0x4F78; return;
            }
            0x417A => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x417B;
                if g.should_yield() { return; }
                continue;
            }
            0x417B => {
                g.tick(12); g.a = g.read8(0xCD6A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4177;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4181;
                if g.should_yield() { return; }
                continue;
            }
            0x4181 => {
                g.tick(12); g.a = g.read8(0xDA46);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4190;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4187;
                if g.should_yield() { return; }
                continue;
            }
            0x4187 => {
                g.tick(16); g.push16(0x418A); g.pc = 0x371B; return;
            }
            0x418A => {
                g.tick(12); g.set_hl(0x41BE);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x4190 => {
                g.tick(12); g.set_hl(0x4111);
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x4198); g.pc = 0x3E84; return;
            }
            0x4198 => {
                g.tick(12); g.a = g.read8(0xCFFA);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x4218;
                    return;
                }
                g.tick(12);
                g.pc = 0x41A0;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_41a0(g: &mut Gb) {
    loop {
        match g.pc {
            0x41A0 => {
                g.tick(12); g.a = g.read8(0xCCE9);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41AA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41A6;
                if g.should_yield() { return; }
                continue;
            }
            0x41A6 => {
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.pc = 0x41AA;
                if g.should_yield() { return; }
            }
            0x41AA => {
                g.tick(12); g.a = g.read8(0xCCE8);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41B6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41B0;
                if g.should_yield() { return; }
                continue;
            }
            0x41B0 => {
                g.tick(8);
                let v_r = g.cb_sla(g.b); g.b = v_r;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x41B6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41B4;
                if g.should_yield() { return; }
                continue;
            }
            0x41B4 => {
                g.tick(8); g.b = 0xFF;
                g.pc = 0x41B6;
                if g.should_yield() { return; }
            }
            0x41B6 => {
                g.tick(16); g.push16(0x41B9); g.pc = 0x3E6D; return;
            }
            0x41B9 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4158;
                    return;
                }
                g.tick(8);
                g.pc = 0x41BC;
                if g.should_yield() { return; }
                continue;
            }
            0x41BC => {
                g.tick(12);
                g.pc = 0x4218;
                if g.should_yield() { return; }
                continue;
            }
            0x41C3 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF91, g.a);
                g.pc = 0x41C7;
                if g.should_yield() { return; }
            }
            0x41C7 => {
                g.tick(16); g.push16(0x41CA); g.pc = 0x4AFC; return;
            }
            0x41CA => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41D2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41CC;
                if g.should_yield() { return; }
                continue;
            }
            0x41CC => {
                g.tick(12); g.set_hl(0xCF91);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(12);
                g.pc = 0x41C7;
                if g.should_yield() { return; }
                continue;
            }
            0x41D2 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.write8(0xCC2F, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0xD162);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.write8(0xCFD8, g.a);
                g.tick(16); g.push16(0x41EA); g.pc = 0x371B; return;
            }
            0x41EA => {
                g.tick(12); g.set_hl(0xC405);
                g.tick(8); g.a = 0x09;
                g.tick(16); g.push16(0x41F2); g.pc = 0x4944; return;
            }
            0x41F2 => {
                g.tick(16); g.push16(0x41F5); g.pc = 0x370F; return;
            }
            0x41F5 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xD057);
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x4204); g.pc = 0x3EB4; return;
            }
            0x4204 => {
                g.tick(12); g.set_hl(0xCCF5);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x420D); g.pc = 0x3EB4; return;
            }
            0x420D => {
                g.tick(16); g.push16(0x4210); g.pc = 0x4C10; return;
            }
            0x4210 => {
                g.tick(16); g.push16(0x4213); g.pc = 0x371B; return;
            }
            0x4213 => {
                g.tick(16); g.push16(0x4216); g.pc = 0x4CFB; return;
            }
            0x4216 => {
                g.tick(12);
                g.pc = 0x4249;
                if g.should_yield() { return; }
                continue;
            }
            0x4218 => {
                g.tick(16); g.push16(0x421B); g.pc = 0x371B; return;
            }
            0x421B => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                g.tick(12); g.set_hl(0x423F);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x422C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4225;
                if g.should_yield() { return; }
                continue;
            }
            0x4225 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF0B, g.a);
                g.tick(12); g.set_hl(0x4244);
                g.pc = 0x422C;
                if g.should_yield() { return; }
            }
            0x422C => {
                g.tick(16); g.push16(0x422F); g.pc = 0x3C36; return;
            }
            0x422F => {
                g.tick(8); g.a = 0x97;
                g.tick(16); g.push16(0x4234); g.pc = 0x3736; return;
            }
            0x4234 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(12); g.set_hl(0x5353);
                g.tick(8); g.b = 0x1E;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x4249 => {
                g.tick(16); g.push16(0x424C); g.pc = 0x4E08; return;
            }
            0x424C => {
                g.tick(12); g.set_hl(0xD014);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x471D;
                    return;
                }
                g.tick(12);
                g.pc = 0x4254;
                if g.should_yield() { return; }
                continue;
            }
            0x4254 => {
                g.tick(12); g.set_hl(0xCFE5);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x453B;
                    return;
                }
                g.tick(12);
                g.pc = 0x425C;
                if g.should_yield() { return; }
                continue;
            }
            0x425C => {
                g.tick(16); g.push16(0x425F); g.pc = 0x370F; return;
            }
            0x425F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD11C, g.a);
                g.tick(12); g.a = g.read8(0xD062);
                g.tick(8); g.alu_and(0x60);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42BC;
                    return;
                }
                g.tick(8);
                g.pc = 0x426A;
                if g.should_yield() { return; }
                continue;
            }
            0x426A => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xF7; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD061);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xF7; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x12);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42BC;
                    return;
                }
                g.tick(8);
                g.pc = 0x4279;
                if g.should_yield() { return; }
                continue;
            }
            0x4279 => {
                g.tick(16); g.push16(0x427C); g.pc = 0x4F78; return;
            }
            0x427C => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x427D;
                if g.should_yield() { return; }
                continue;
            }
            0x427D => {
                g.tick(12); g.a = g.read8(0xD077);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4282;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_4282(g: &mut Gb) {
    loop {
        match g.pc {
            0x4282 => {
                g.tick(12); g.a = g.read8(0xD017);
                g.tick(8); g.alu_and(0x27);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42BC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4289;
                if g.should_yield() { return; }
                continue;
            }
            0x4289 => {
                g.tick(12); g.a = g.read8(0xD061);
                g.tick(8); g.alu_and(0x21);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42BC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4290;
                if g.should_yield() { return; }
                continue;
            }
            0x4290 => {
                g.tick(12); g.a = g.read8(0xD066);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x429E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4297;
                if g.should_yield() { return; }
                continue;
            }
            0x4297 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCCDC, g.a);
                g.tick(12);
                g.pc = 0x42BC;
                if g.should_yield() { return; }
                continue;
            }
            0x429E => {
                g.tick(12); g.a = g.read8(0xCD6A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42BC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42A4;
                if g.should_yield() { return; }
                continue;
            }
            0x42A4 => {
                g.tick(12); g.write8(0xCCDB, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD07B, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(16); g.push16(0x42B2); g.pc = 0x5320; return;
            }
            0x42B2 => {
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x42B6); g.pc = 0x371B; return;
            }
            0x42B6 => {
                g.tick(16); g.push16(0x42B9); g.pc = 0x4E1F; return;
            }
            0x42B9 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4249;
                    return;
                }
                g.tick(8);
                g.pc = 0x42BC;
                if g.should_yield() { return; }
                continue;
            }
            0x42BC => {
                g.tick(16); g.push16(0x42BF); g.pc = 0x56D6; return;
            }
            0x42BF => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42FB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42C6;
                if g.should_yield() { return; }
                continue;
            }
            0x42C6 => {
                g.tick(12); g.a = g.read8(0xCC3E);
                g.tick(8); g.alu_cp(0x0F);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4218;
                    return;
                }
                g.tick(12);
                g.pc = 0x42CE;
                if g.should_yield() { return; }
                continue;
            }
            0x42CE => {
                g.tick(8); g.alu_cp(0x0E);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42FB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42D2;
                if g.should_yield() { return; }
                continue;
            }
            0x42D2 => {
                g.tick(8); g.alu_cp(0x0D);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42FB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42D6;
                if g.should_yield() { return; }
                continue;
            }
            0x42D6 => {
                g.tick(8); g.alu_sub(0x04);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x42FB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42DA;
                if g.should_yield() { return; }
                continue;
            }
            0x42DA => {
                g.tick(12); g.a = g.read8(0xD061);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42F3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42E1;
                if g.should_yield() { return; }
                continue;
            }
            0x42E1 => {
                g.tick(12); g.a = g.read8(0xCC2E);
                g.tick(12); g.set_hl(0xD01B);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x76);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42F3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42F0;
                if g.should_yield() { return; }
                continue;
            }
            0x42F0 => {
                g.tick(12); g.write8(0xCCDC, g.a);
                g.pc = 0x42F3;
                if g.should_yield() { return; }
            }
            0x42F3 => {
                g.tick(12); g.set_hl(0x67E1);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x42FB); g.pc = 0x3E84; return;
            }
            0x42FB => {
                g.tick(12); g.a = g.read8(0xCCDC);
                g.tick(8); g.alu_cp(0x62);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x430C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4302;
                if g.should_yield() { return; }
                continue;
            }
            0x4302 => {
                g.tick(12); g.a = g.read8(0xCCDD);
                g.tick(8); g.alu_cp(0x62);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x432A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4309;
                if g.should_yield() { return; }
                continue;
            }
            0x4309 => {
                g.tick(16);
                g.pc = 0x4393;
                return;
            }
            0x430A => {
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.pc = 0x430C;
                if g.should_yield() { return; }
            }
            0x430C => {
                g.tick(12); g.a = g.read8(0xCCDD);
                g.tick(8); g.alu_cp(0x62);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4353;
                    return;
                }
                g.tick(8);
                g.pc = 0x4313;
                if g.should_yield() { return; }
                continue;
            }
            0x4313 => {
                g.tick(12); g.a = g.read8(0xCCDC);
                g.tick(8); g.alu_cp(0x44);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4323;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x431A;
                if g.should_yield() { return; }
                continue;
            }
            0x431A => {
                g.tick(12); g.a = g.read8(0xCCDD);
                g.tick(8); g.alu_cp(0x44);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x432A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4321;
                if g.should_yield() { return; }
                continue;
            }
            0x4321 => {
                g.tick(12);
                g.pc = 0x4353;
                return;
            }
            0x4323 => {
                g.tick(12); g.a = g.read8(0xCCDD);
                g.tick(8); g.alu_cp(0x44);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4393;
                    return;
                }
                g.tick(8);
                g.pc = 0x432A;
                if g.should_yield() { return; }
                continue;
            }
            0x432A => {
                g.tick(12); g.set_de(0xD028);
                g.tick(12); g.set_hl(0xCFF9);
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x4335); g.pc = 0x3A7B; return;
            }
            0x4335 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x433B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4337;
                if g.should_yield() { return; }
                continue;
            }
            0x4337 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4393;
                    return;
                }
                g.tick(8);
                g.pc = 0x4339;
                if g.should_yield() { return; }
                continue;
            }
            0x4339 => {
                g.tick(12);
                g.pc = 0x4353;
                return;
            }
            0x433B => {
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x434A;
                    return;
                }
                g.tick(8);
                g.pc = 0x4341;
                if g.should_yield() { return; }
                continue;
            }
            0x4341 => {
                g.tick(16); g.push16(0x4344); g.pc = 0x7027; return;
            }
            0x4344 => {
                g.tick(8); g.alu_cp(0x80);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4393;
                    return;
                }
                g.tick(8);
                g.pc = 0x4348;
                if g.should_yield() { return; }
                continue;
            }
            0x4348 => {
                g.tick(12);
                g.pc = 0x4353;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_434a(g: &mut Gb) {
    loop {
        match g.pc {
            0x434A => {
                g.tick(16); g.push16(0x434D); g.pc = 0x7027; return;
            }
            0x434D => {
                g.tick(8); g.alu_cp(0x80);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4353;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4351;
                if g.should_yield() { return; }
                continue;
            }
            0x4351 => {
                g.tick(12);
                g.pc = 0x4393;
                if g.should_yield() { return; }
                continue;
            }
            0x4353 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(12); g.set_hl(0x65B2);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x435F); g.pc = 0x3E84; return;
            }
            0x435F => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x436E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4361;
                if g.should_yield() { return; }
                continue;
            }
            0x4361 => {
                g.tick(16); g.push16(0x4364); g.pc = 0x6842; return;
            }
            0x4364 => {
                g.tick(12); g.a = g.read8(0xD077);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4369;
                if g.should_yield() { return; }
                continue;
            }
            0x4369 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x471D;
                    return;
                }
                g.tick(12);
                g.pc = 0x436E;
                if g.should_yield() { return; }
                continue;
            }
            0x436E => {
                g.tick(16); g.push16(0x4371); g.pc = 0x43D3; return;
            }
            0x4371 => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x453B;
                    return;
                }
                g.tick(12);
                g.pc = 0x4374;
                if g.should_yield() { return; }
                continue;
            }
            0x4374 => {
                g.tick(16); g.push16(0x4377); g.pc = 0x4E1F; return;
            }
            0x4377 => {
                g.tick(16); g.push16(0x437A); g.pc = 0x57D0; return;
            }
            0x437A => {
                g.tick(12); g.a = g.read8(0xD077);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x437F;
                if g.should_yield() { return; }
                continue;
            }
            0x437F => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x453B;
                    return;
                }
                g.tick(12);
                g.pc = 0x4384;
                if g.should_yield() { return; }
                continue;
            }
            0x4384 => {
                g.tick(16); g.push16(0x4387); g.pc = 0x43D3; return;
            }
            0x4387 => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x471D;
                    return;
                }
                g.tick(12);
                g.pc = 0x438A;
                if g.should_yield() { return; }
                continue;
            }
            0x438A => {
                g.tick(16); g.push16(0x438D); g.pc = 0x4E1F; return;
            }
            0x438D => {
                g.tick(16); g.push16(0x4390); g.pc = 0x4525; return;
            }
            0x4390 => {
                g.tick(16);
                g.pc = 0x4249;
                return;
            }
            0x4393 => {
                g.tick(16); g.push16(0x4396); g.pc = 0x57D0; return;
            }
            0x4396 => {
                g.tick(12); g.a = g.read8(0xD077);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x439B;
                if g.should_yield() { return; }
                continue;
            }
            0x439B => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x453B;
                    return;
                }
                g.tick(12);
                g.pc = 0x43A0;
                if g.should_yield() { return; }
                continue;
            }
            0x43A0 => {
                g.tick(16); g.push16(0x43A3); g.pc = 0x43D3; return;
            }
            0x43A3 => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x471D;
                    return;
                }
                g.tick(12);
                g.pc = 0x43A6;
                if g.should_yield() { return; }
                continue;
            }
            0x43A6 => {
                g.tick(16); g.push16(0x43A9); g.pc = 0x4E1F; return;
            }
            0x43A9 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(12); g.set_hl(0x65B2);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x43B5); g.pc = 0x3E84; return;
            }
            0x43B5 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x43C4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x43B7;
                if g.should_yield() { return; }
                continue;
            }
            0x43B7 => {
                g.tick(16); g.push16(0x43BA); g.pc = 0x6842; return;
            }
            0x43BA => {
                g.tick(12); g.a = g.read8(0xD077);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x43BF;
                if g.should_yield() { return; }
                continue;
            }
            0x43BF => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x471D;
                    return;
                }
                g.tick(12);
                g.pc = 0x43C4;
                if g.should_yield() { return; }
                continue;
            }
            0x43C4 => {
                g.tick(16); g.push16(0x43C7); g.pc = 0x43D3; return;
            }
            0x43C7 => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x453B;
                    return;
                }
                g.tick(12);
                g.pc = 0x43CA;
                if g.should_yield() { return; }
                continue;
            }
            0x43CA => {
                g.tick(16); g.push16(0x43CD); g.pc = 0x4E1F; return;
            }
            0x43CD => {
                g.tick(16); g.push16(0x43D0); g.pc = 0x4525; return;
            }
            0x43D0 => {
                g.tick(16);
                g.pc = 0x4249;
                return;
            }
            0x43D3 => {
                g.tick(12); g.set_hl(0xD014);
                g.tick(12); g.set_de(0xD017);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x43E4;
                    return;
                }
                g.tick(8);
                g.pc = 0x43DE;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_43de(g: &mut Gb) {
    loop {
        match g.pc {
            0x43DE => {
                g.tick(12); g.set_hl(0xCFE5);
                g.tick(12); g.set_de(0xCFE8);
                g.pc = 0x43E4;
                if g.should_yield() { return; }
            }
            0x43E4 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_and(0x18);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4405;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x43E9;
                if g.should_yield() { return; }
                continue;
            }
            0x43E9 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x4444);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_and(0x10);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x43F5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x43F2;
                if g.should_yield() { return; }
                continue;
            }
            0x43F2 => {
                g.tick(12); g.set_hl(0x4449);
                g.pc = 0x43F5;
                if g.should_yield() { return; }
            }
            0x43F5 => {
                g.tick(16); g.push16(0x43F8); g.pc = 0x3C36; return;
            }
            0x43F8 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(8); g.a = 0xBA;
                g.tick(16); g.push16(0x4401); g.pc = 0x7093; return;
            }
            0x4401 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x4405); g.pc = 0x4453; return;
            }
            0x4405 => {
                g.tick(12); g.set_de(0xD062);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4410;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x440D;
                if g.should_yield() { return; }
                continue;
            }
            0x440D => {
                g.tick(12); g.set_de(0xD067);
                g.pc = 0x4410;
                if g.should_yield() { return; }
            }
            0x4410 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4437;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4414;
                if g.should_yield() { return; }
                continue;
            }
            0x4414 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.alu_xor(0x01);
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(8); g.a = 0x47;
                g.tick(16); g.push16(0x4425); g.pc = 0x7093; return;
            }
            0x4425 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x442C); g.pc = 0x4453; return;
            }
            0x442C => {
                g.tick(16); g.push16(0x442F); g.pc = 0x44B9; return;
            }
            0x442F => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x444E);
                g.tick(16); g.push16(0x4436); g.pc = 0x3C36; return;
            }
            0x4436 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x4437;
                if g.should_yield() { return; }
            }
            0x4437 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x443A;
                if g.should_yield() { return; }
                continue;
            }
            0x443A => {
                g.tick(16); g.push16(0x443D); g.pc = 0x4E1F; return;
            }
            0x443D => {
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x4442); g.pc = 0x372F; return;
            }
            0x4442 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4453 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x000E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCEEA, g.a);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEE9, g.a);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.c); g.c = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.c); g.c = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.c); g.c = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.c); g.c = v_r;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4474;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4473;
                if g.should_yield() { return; }
                continue;
            }
            0x4473 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.pc = 0x4474;
                if g.should_yield() { return; }
            }
            0x4474 => {
                g.tick(12); g.set_hl(0xD063);
                g.tick(12); g.set_de(0xD06B);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4485;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x447F;
                if g.should_yield() { return; }
                continue;
            }
            0x447F => {
                g.tick(12); g.set_hl(0xD068);
                g.tick(12); g.set_de(0xD070);
                g.pc = 0x4485;
                if g.should_yield() { return; }
            }
            0x4485 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4495;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4489;
                if g.should_yield() { return; }
                continue;
            }
            0x4489 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.set_hl(0x0000);
                g.pc = 0x448F;
                if g.should_yield() { return; }
            }
            0x448F => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x448F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4493;
                if g.should_yield() { return; }
                continue;
            }
            0x4493 => {
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.pc = 0x4495;
                if g.should_yield() { return; }
            }
            0x4495 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEEB, g.a);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(12); g.write8(0xCEED, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEEC, g.a);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xCEEE, g.a);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x44B4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x44AB;
                if g.should_yield() { return; }
                continue;
            }
            0x44AB => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xCEED, g.a);
                g.tick(12); g.write8(0xCEEE, g.a);
                g.pc = 0x44B4;
                if g.should_yield() { return; }
            }
            0x44B4 => {
                g.tick(16); g.push16(0x44B7); g.pc = 0x450C; return;
            }
            0x44B7 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x44B9 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCFF3);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x44C5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x44C2;
                if g.should_yield() { return; }
                continue;
            }
            0x44C2 => {
                g.tick(12); g.set_hl(0xD022);
                g.pc = 0x44C5;
                if g.should_yield() { return; }
            }
            0x44C5 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCEEA, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEE9, g.a);
                g.tick(12); g.set_de(0xFFF2);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEEB, g.a);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(12); g.write8(0xCEED, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCEEC, g.a);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCEEE, g.a);
                g.tick(12); g.a = g.read8(0xCEE9);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(12); g.a = g.read8(0xCEEA);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x44FB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x44F1;
                if g.should_yield() { return; }
                continue;
            }
            0x44F1 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCEEE, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xCEED, g.a);
                g.pc = 0x44FB;
                if g.should_yield() { return; }
            }
            0x44FB => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(8); g.alu_xor(0x01);
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(16); g.push16(0x4504); g.pc = 0x450C; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_4504(g: &mut Gb) {
    loop {
        match g.pc {
            0x4504 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(8); g.alu_xor(0x01);
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x450C => {
                g.tick(12); g.set_hl(0xC45E);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = 0x01;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x451A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4516;
                if g.should_yield() { return; }
                continue;
            }
            0x4516 => {
                g.tick(12); g.set_hl(0xC3CA);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x451A;
                if g.should_yield() { return; }
            }
            0x451A => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.write8(0xCF93, g.a);
                g.tick(8); g.a = 0x48;
                g.tick(16); g.push16(0x4523); g.pc = 0x3EB4; return;
            }
            0x4523 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4525 => {
                g.tick(12); g.a = g.read8(0xD069);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4530;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x452B;
                if g.should_yield() { return; }
                continue;
            }
            0x452B => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.pc = 0x4530;
                if g.should_yield() { return; }
            }
            0x4530 => {
                g.tick(12); g.a = g.read8(0xD06E);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4535;
                if g.should_yield() { return; }
                continue;
            }
            0x4535 => {
                g.tick(12); g.set_hl(0xD066);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x453B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCCF0, g.a);
                g.tick(16); g.push16(0x4542); g.pc = 0x457D; return;
            }
            0x4542 => {
                g.tick(16); g.push16(0x4545); g.pc = 0x4AE8; return;
            }
            0x4545 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x489C;
                    return;
                }
                g.tick(12);
                g.pc = 0x454A;
                if g.should_yield() { return; }
                continue;
            }
            0x454A => {
                g.tick(12); g.set_hl(0xD014);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x4552); g.pc = 0x4E25; return;
                }
                g.tick(12);
                g.pc = 0x4552;
                if g.should_yield() { return; }
                continue;
            }
            0x4552 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4557;
                if g.should_yield() { return; }
                continue;
            }
            0x4557 => {
                g.tick(16); g.push16(0x455A); g.pc = 0x4665; return;
            }
            0x455A => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x46B8;
                    return;
                }
                g.tick(12);
                g.pc = 0x455D;
                if g.should_yield() { return; }
                continue;
            }
            0x455D => {
                g.tick(12); g.set_hl(0xD014);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x456B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4564;
                if g.should_yield() { return; }
                continue;
            }
            0x4564 => {
                g.tick(16); g.push16(0x4567); g.pc = 0x47FF; return;
            }
            0x4567 => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4568;
                if g.should_yield() { return; }
                continue;
            }
            0x4568 => {
                g.tick(16); g.push16(0x456B); g.pc = 0x483C; return;
            }
            0x456B => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(16); g.push16(0x4573); g.pc = 0x467A; return;
            }
            0x4573 => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4218;
                    return;
                }
                g.tick(12);
                g.pc = 0x4576;
                if g.should_yield() { return; }
                continue;
            }
            0x4576 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(16);
                g.pc = 0x4249;
                return;
            }
            0x457D => {
                g.tick(16); g.push16(0x4580); g.pc = 0x4E08; return;
            }
            0x4580 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4595;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4586;
                if g.should_yield() { return; }
                continue;
            }
            0x4586 => {
                g.tick(12); g.a = g.read8(0xCFE7);
                g.tick(12); g.set_hl(0xD8A4);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x4592); g.pc = 0x3A74; return;
            }
            0x4592 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x4595;
                if g.should_yield() { return; }
            }
            0x4595 => {
                g.tick(12); g.set_hl(0xD061);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFB; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD073, g.a);
                g.tick(12); g.set_hl(0xD064);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xD071, g.a);
                g.tick(12); g.write8(0xCCEF, g.a);
                g.tick(12); g.write8(0xCCF3, g.a);
                g.tick(12); g.set_hl(0xCCF1);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC410);
                g.tick(12); g.set_de(0xC424);
                g.tick(16); g.push16(0x45BD); g.pc = 0x48F8; return;
            }
            0x45BD => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x040B);
                g.tick(16); g.push16(0x45C6); g.pc = 0x1692; return;
            }
            0x45C6 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45E9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x45CC;
                if g.should_yield() { return; }
                continue;
            }
            0x45CC => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC0F1, g.a);
                g.tick(12); g.write8(0xC0F2, g.a);
                g.tick(8); g.a = 0x9E;
                g.tick(16); g.push16(0x45D8); g.pc = 0x3736; return;
            }
            0x45D8 => {
                g.tick(12); g.a = g.read8(0xC02A);
                g.tick(8); g.alu_cp(0x9E);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45D8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x45DF;
                if g.should_yield() { return; }
                continue;
            }
            0x45DF => {
                g.tick(8); g.a = 0x95;
                g.tick(16); g.push16(0x45E4); g.pc = 0x2238; return;
            }
            0x45E4 => {
                g.tick(16); g.push16(0x45E7); g.pc = 0x373E; return;
            }
            0x45E7 => {
                g.tick(12);
                g.pc = 0x45F1;
                return;
            }
            0x45E9 => {
                g.tick(16); g.push16(0x45EC); g.pc = 0x4659; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_0f_45ec(g: &mut Gb) {
    loop {
        match g.pc {
            0x45EC => {
                g.tick(8); g.a = 0xF9;
                g.tick(16); g.push16(0x45F1); g.pc = 0x4710; return;
            }
            0x45F1 => {
                g.tick(12); g.set_hl(0xD014);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4601;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x45F8;
                if g.should_yield() { return; }
                continue;
            }
            0x45F8 => {
                g.tick(12); g.a = g.read8(0xCCF0);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4601;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x45FE;
                if g.should_yield() { return; }
                continue;
            }
            0x45FE => {
                g.tick(16); g.push16(0x4601); g.pc = 0x475E; return;
            }
            0x4601 => {
                g.tick(16); g.push16(0x4604); g.pc = 0x4AE8; return;
            }
            0x4604 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4607;
                if g.should_yield() { return; }
                continue;
            }
            0x4607 => {
                g.tick(12); g.set_hl(0x4654);
                g.tick(16); g.push16(0x460D); g.pc = 0x3C36; return;
            }
            0x460D => {
                g.tick(16); g.push16(0x4610); g.pc = 0x7020; return;
            }
            0x4610 => {
                g.tick(16); g.push16(0x4613); g.pc = 0x370F; return;
            }
            0x4611 => {
                g.tick(4); g.op_rrca();
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.pc = 0x4613;
                if g.should_yield() { return; }
            }
            0x4613 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF0B, g.a);
                g.tick(8); g.b = 0x4B;
                g.tick(16); g.push16(0x461C); g.pc = 0x3422; return;
            }
            0x461C => {
                g.tick(8); g.push16(g.af());
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x462A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x461F;
                if g.should_yield() { return; }
                continue;
            }
            0x461F => {
                g.tick(12); g.set_hl(0xD001);
                g.tick(8); g.b = 0x07;
                g.pc = 0x4624;
                if g.should_yield() { return; }
            }
            0x4624 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); let v_r = g.cb_srl(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4624;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x462A;
                if g.should_yield() { return; }
                continue;
            }
            0x462A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(12); g.set_hl(0x525F);
                g.tick(8); g.b = 0x15;
                g.tick(16); g.push16(0x4636); g.pc = 0x3E84; return;
            }
            0x4636 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4638;
                if g.should_yield() { return; }
                continue;
            }
            0x4638 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(8); g.b = 0x00;
                g.pc = 0x4642;
                if g.should_yield() { return; }
            }
            0x4642 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8);
                let v_r = g.cb_rl(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4642;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4648;
                if g.should_yield() { return; }
                continue;
            }
            0x4648 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xD057, g.a);
                g.tick(12); g.set_hl(0x525F);
                g.tick(8); g.b = 0x15;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x4659 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD082, g.a);
                g.tick(12); g.write8(0xC02A, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCCF6, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4665 => {
                g.tick(12); g.a = g.read8(0xD89B);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xD8A4);
                g.tick(12); g.set_de(0x002C);
                g.pc = 0x4670;
                if g.should_yield() { return; }
            }
            0x4670 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4670;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4678;
                if g.should_yield() { return; }
                continue;
            }
            0x4678 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x467A => {
                g.tick(12); g.set_hl(0xCF1D);
                g.tick(8); g.e = 0x30;
                g.tick(16); g.push16(0x4682); g.pc = 0x4F55; return;
            }
            0x4682 => {
                g.tick(8); g.a = 0xE4;
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x468B); g.pc = 0x3040; return;
            }
            0x468B => {
                g.tick(16); g.push16(0x468E); g.pc = 0x3061; return;
            }
            0x468E => {
                g.tick(12); g.set_hl(0x68ED);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x4696); g.pc = 0x3E84; return;
            }
            0x4696 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x46A9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x469D;
                if g.should_yield() { return; }
                continue;
            }
            0x469D => {
                g.tick(16); g.push16(0x46A0); g.pc = 0x5777; return;
            }
            0x46A0 => {
                g.tick(12); g.a = g.read8(0xCC3E);
                g.tick(8); g.alu_cp(0x0F);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x46A6;
                if g.should_yield() { return; }
                continue;
            }
            0x46A6 => {
                g.tick(16); g.push16(0x46A9); g.pc = 0x371B; return;
            }
            0x46A9 => {
                g.tick(16); g.push16(0x46AC); g.pc = 0x4973; return;
            }
            0x46AC => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFCB, g.a);
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(12); g.write8(0xCCD5, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x46B8 => {
                g.tick(16); g.push16(0x46BB); g.pc = 0x4659; return;
            }
            0x46BB => {
                g.tick(8); g.b = 0xFC;
                g.tick(12); g.a = g.read8(0xD05B);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x46C5;
                    return;
                }
                g.tick(8);
                g.pc = 0x46C3;
                if g.should_yield() { return; }
                continue;
            }
            0x46C3 => {
                g.tick(8); g.b = 0xF6;
                g.pc = 0x46C5;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

