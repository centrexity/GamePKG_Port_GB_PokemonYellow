// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x1C (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_1c_4000(g: &mut Gb) {
    loop {
        match g.pc {
            0x4000 => {
                g.tick(8); g.a = 0xF9;
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(8); g.a = 0xA4;
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x400B); g.pc = 0x3040; return;
            }
            0x400B => {
                g.tick(16); g.push16(0x400E); g.pc = 0x3061; return;
            }
            0x400E => {
                g.tick(12); g.set_de(0x4757);
                g.tick(12); g.set_hl(0x8A00);
                g.tick(12); g.set_bc(0x1E01);
                g.tick(16); g.push16(0x401A); g.pc = 0x15FE; return;
            }
            0x401A => {
                g.tick(12); g.set_de(0x4857);
                g.tick(12); g.set_hl(0x8A10);
                g.tick(12); g.set_bc(0x1E01);
                g.tick(16); g.push16(0x4026); g.pc = 0x15FE; return;
            }
            0x4026 => {
                g.tick(12); g.set_de(0x41B6);
                g.tick(12); g.set_hl(0x8A20);
                g.tick(12); g.set_bc(0x1C01);
                g.tick(16); g.push16(0x4032); g.pc = 0x15FE; return;
            }
            0x4032 => {
                g.tick(12); g.set_hl(0x4166);
                g.tick(12); g.set_de(0xC360);
                g.tick(12); g.set_bc(0x0040);
                g.tick(16); g.push16(0x403E); g.pc = 0x00B1; return;
            }
            0x403E => {
                g.tick(12); g.set_hl(0x41A6);
                g.tick(12); g.set_de(0xC300);
                g.tick(12); g.set_bc(0x0010);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x404A => {
                g.tick(16); g.push16(0x404D); g.pc = 0x4000; return;
            }
            0x404D => {
                g.tick(8); g.a = 0xC2;
                g.tick(16); g.push16(0x4052); g.pc = 0x2238; return;
            }
            0x4052 => {
                g.tick(12); g.set_hl(0xC300);
                g.tick(12); g.set_bc(0xA004);
                g.pc = 0x4058;
                if g.should_yield() { return; }
            }
            0x4058 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.pc = 0x405A;
                if g.should_yield() { return; }
            }
            0x405A => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_add(0xFC);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x405A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4067;
                if g.should_yield() { return; }
                continue;
            }
            0x4067 => {
                g.tick(8); g.c = 0x01;
                g.tick(16); g.push16(0x406C); g.pc = 0x10BA; return;
            }
            0x406C => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x406F;
                if g.should_yield() { return; }
                continue;
            }
            0x406F => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x50);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4076;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4074;
                if g.should_yield() { return; }
                continue;
            }
            0x4074 => {
                g.tick(12);
                g.pc = 0x4058;
                if g.should_yield() { return; }
                continue;
            }
            0x4076 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4058;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4079;
                if g.should_yield() { return; }
                continue;
            }
            0x4079 => {
                g.tick(12); g.set_hl(0xC300);
                g.tick(8); g.c = 0x04;
                g.tick(12); g.set_de(0x0004);
                g.pc = 0x4081;
                if g.should_yield() { return; }
            }
            0x4081 => {
                g.tick(8); g.write8(g.hl(), 0xA0);
                g.tick(8); g.alu_add_hl(g.de());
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
            0x4087 => {
                g.tick(8); g.b = 0x03;
                g.pc = 0x4089;
                if g.should_yield() { return; }
            }
            0x4089 => {
                g.tick(12); g.set_hl(0xFF48);
                g.tick(8);
                let v_t = g.read8(g.hl()); let v_r = g.cb_rrc(v_t); g.write8(g.hl(), v_r);
                g.tick(8);
                let v_t = g.read8(g.hl()); let v_r = g.cb_rrc(v_t); g.write8(g.hl(), v_r);
                g.tick(16); g.push16(0x4093); g.pc = 0x3040; return;
            }
            0x4093 => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x4098); g.pc = 0x10BA; return;
            }
            0x4098 => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4099;
                if g.should_yield() { return; }
                continue;
            }
            0x4099 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4089;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x409C;
                if g.should_yield() { return; }
                continue;
            }
            0x409C => {
                g.tick(12); g.set_de(0xC300);
                g.tick(8); g.a = 0x18;
                g.pc = 0x40A1;
                if g.should_yield() { return; }
            }
            0x40A1 => {
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_hl(0x4101);
                g.tick(12); g.set_bc(0x0004);
                g.tick(16); g.push16(0x40AB); g.pc = 0x00B1; return;
            }
            0x40AB => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40A1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40AF;
                if g.should_yield() { return; }
                continue;
            }
            0x40AF => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(12); g.set_hl(0x4105);
                g.tick(8); g.c = 0x06;
                g.pc = 0x40B8;
                if g.should_yield() { return; }
            }
            0x40B8 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xC350);
                g.tick(8); g.c = 0x04;
                g.pc = 0x40C3;
                if g.should_yield() { return; }
            }
            0x40C3 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40E8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40C8;
                if g.should_yield() { return; }
                continue;
            }
            0x40C8 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.push16(g.bc());
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x40D1;
                if g.should_yield() { return; }
            }
            0x40D1 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0xF0);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40C3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40DC;
                if g.should_yield() { return; }
                continue;
            }
            0x40DB => {
                g.tick(8); g.push16(0x40DC); g.pc = 0x0020; return;
            }
            0x40DC => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0x18);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40E8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40E3;
                if g.should_yield() { return; }
                continue;
            }
            0x40E3 => {
                g.tick(8); g.alu_add(0x06);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.pc = 0x40E8;
                if g.should_yield() { return; }
            }
            0x40E8 => {
                g.tick(16); g.push16(0x40EB); g.pc = 0x4142; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_40eb(g: &mut Gb) {
    loop {
        match g.pc {
            0x40EB => {
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_hl(0xC310);
                g.tick(12); g.set_de(0xC300);
                g.tick(12); g.set_bc(0x0050);
                g.tick(16); g.push16(0x40F8); g.pc = 0x00B1; return;
            }
            0x40F8 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x40FC;
                if g.should_yield() { return; }
                continue;
            }
            0x40FC => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40B8;
                    return;
                }
                g.tick(8);
                g.pc = 0x40FF;
                if g.should_yield() { return; }
                continue;
            }
            0x40FF => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4142 => {
                g.tick(8); g.b = 0x08;
                g.pc = 0x4144;
                if g.should_yield() { return; }
            }
            0x4144 => {
                g.tick(12); g.set_hl(0xC35C);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(12); g.set_de(0xFFFC);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x414E;
                if g.should_yield() { return; }
            }
            0x414E => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x414E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4153;
                if g.should_yield() { return; }
                continue;
            }
            0x4153 => {
                g.tick(8); g.a = g.read8(0xFF49);
                g.tick(8); g.alu_xor(0xA0);
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x415C); g.pc = 0x3061; return;
            }
            0x415C => {
                g.tick(8); g.c = 0x03;
                g.tick(16); g.push16(0x4161); g.pc = 0x10BA; return;
            }
            0x4161 => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4162;
                if g.should_yield() { return; }
                continue;
            }
            0x4162 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4144;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4165;
                if g.should_yield() { return; }
                continue;
            }
            0x4165 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x41C6 => {
                g.tick(16); g.push16(0x41C9); g.pc = 0x447B; return;
            }
            0x41C9 => {
                g.tick(16); g.push16(0x41CC); g.pc = 0x16DD; return;
            }
            0x41CC => {
                g.tick(8); g.c = 0x64;
                g.tick(16); g.push16(0x41D1); g.pc = 0x372F; return;
            }
            0x41D1 => {
                g.tick(16); g.push16(0x41D4); g.pc = 0x3683; return;
            }
            0x41D4 => {
                g.tick(16); g.push16(0x41D7); g.pc = 0x36A3; return;
            }
            0x41D7 => {
                g.tick(16); g.push16(0x41DA); g.pc = 0x0061; return;
            }
            0x41DA => {
                g.tick(12); g.set_hl(0x9800);
                g.tick(12); g.set_bc(0x0800);
                g.tick(8); g.a = 0x7F;
                g.tick(16); g.push16(0x41E5); g.pc = 0x166E; return;
            }
            0x41E5 => {
                g.tick(16); g.push16(0x41E8); g.pc = 0x007B; return;
            }
            0x41E8 => {
                g.tick(12); g.set_hl(0xFF40);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xCC5B);
                g.tick(12); g.set_bc(0x0060);
                g.tick(16); g.push16(0x41F7); g.pc = 0x166E; return;
            }
            0x41F7 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(12); g.write8(0xD0A9, g.a);
                g.tick(12); g.write8(0xD357, g.a);
                g.tick(12); g.write8(0xCD40, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xD5A1);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4211;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4210;
                if g.should_yield() { return; }
                continue;
            }
            0x4210 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.pc = 0x4211;
                if g.should_yield() { return; }
            }
            0x4211 => {
                g.tick(8); g.a = 0x90;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(8); g.c = 0x1F;
                g.tick(8); g.a = 0xCA;
                g.tick(16); g.push16(0x421C); g.pc = 0x2211; return;
            }
            0x421C => {
                g.tick(12); g.set_hl(0xD163);
                g.tick(8); g.c = 0xFF;
                g.pc = 0x4221;
                if g.should_yield() { return; }
            }
            0x4221 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4266;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4226;
                if g.should_yield() { return; }
                continue;
            }
            0x4226 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xCD3E, g.a);
                g.tick(12); g.set_hl(0xD18B);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x4239); g.pc = 0x3A74; return;
            }
            0x4239 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCD3F, g.a);
                g.tick(16); g.push16(0x4240); g.pc = 0x42A2; return;
            }
            0x4240 => {
                g.tick(16); g.push16(0x4243); g.pc = 0x430E; return;
            }
            0x4243 => {
                g.tick(8); g.c = 0x50;
                g.tick(16); g.push16(0x4248); g.pc = 0x372F; return;
            }
            0x4248 => {
                g.tick(12); g.set_hl(0xC4A6);
                g.tick(12); g.set_bc(0x030E);
                g.tick(16); g.push16(0x4251); g.pc = 0x16F0; return;
            }
            0x4251 => {
                g.tick(12); g.set_hl(0xC4D0);
                g.tick(12); g.set_de(0x4295);
                g.tick(16); g.push16(0x425A); g.pc = 0x1723; return;
            }
            0x425A => {
                g.tick(8); g.c = 0xB4;
                g.tick(16); g.push16(0x425F); g.pc = 0x372F; return;
            }
            0x425F => {
                g.tick(16); g.push16(0x4262); g.pc = 0x1E96; return;
            }
            0x4262 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x4221;
                if g.should_yield() { return; }
                continue;
            }
            0x4266 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0xCC5B);
                g.tick(12); g.set_bc(0x0010);
                g.tick(16); g.push16(0x4271); g.pc = 0x3A74; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_4271(g: &mut Gb) {
    loop {
        match g.pc {
            0x4271 => {
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(12); g.set_hl(0x7E2E);
                g.tick(8); g.b = 0x1C;
                g.tick(16); g.push16(0x427B); g.pc = 0x3E84; return;
            }
            0x427B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD40, g.a);
                g.tick(16); g.push16(0x4286); g.pc = 0x42A2; return;
            }
            0x4286 => {
                g.tick(16); g.push16(0x4289); g.pc = 0x43D1; return;
            }
            0x4289 => {
                g.tick(16); g.push16(0x428C); g.pc = 0x447B; return;
            }
            0x428C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(12); g.set_hl(0xFF40);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xF7; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x42A2 => {
                g.tick(16); g.push16(0x42A5); g.pc = 0x16DD; return;
            }
            0x42A5 => {
                g.tick(8); g.a = 0xD0;
                g.tick(8); g.write8(0xFFAF, g.a);
                g.tick(8); g.a = 0xC0;
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(12); g.write8(0xCFD8, g.a);
                g.tick(12); g.write8(0xCF1C, g.a);
                g.tick(12); g.a = g.read8(0xCD40);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42C7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42C2;
                if g.should_yield() { return; }
                continue;
            }
            0x42C2 => {
                g.tick(16); g.push16(0x42C5); g.pc = 0x4390; return;
            }
            0x42C5 => {
                g.tick(12);
                g.pc = 0x42D5;
                if g.should_yield() { return; }
                continue;
            }
            0x42C7 => {
                g.tick(12); g.set_hl(0xC410);
                g.tick(16); g.push16(0x42CD); g.pc = 0x132F; return;
            }
            0x42CD => {
                g.tick(16); g.push16(0x42D0); g.pc = 0x1149; return;
            }
            0x42D0 => {
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x42D5); g.pc = 0x3EB4; return;
            }
            0x42D5 => {
                g.tick(8); g.b = 0x0B;
                g.tick(8); g.c = 0x00;
                g.tick(16); g.push16(0x42DC); g.pc = 0x3E05; return;
            }
            0x42DC => {
                g.tick(8); g.a = 0xE4;
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x42E3); g.pc = 0x3021; return;
            }
            0x42E3 => {
                g.tick(8); g.c = 0x31;
                g.tick(16); g.push16(0x42E8); g.pc = 0x43C7; return;
            }
            0x42E8 => {
                g.tick(8); g.d = 0xA0;
                g.tick(8); g.e = 0x04;
                g.tick(12); g.a = g.read8(0xCF1A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42F4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42F2;
                if g.should_yield() { return; }
                continue;
            }
            0x42F2 => {
                g.tick(8);
                let v_r = g.cb_sla(g.e); g.e = v_r;
                g.pc = 0x42F4;
                if g.should_yield() { return; }
            }
            0x42F4 => {
                g.tick(16); g.push16(0x42F7); g.pc = 0x4302; return;
            }
            0x42F7 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFAF, g.a);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16); g.push16(0x42FE); g.pc = 0x43C7; return;
            }
            0x42FE => {
                g.tick(8); g.d = 0x00;
                g.tick(8); g.e = 0xFC;
                g.pc = 0x4302;
                if g.should_yield() { return; }
            }
            0x4302 => {
                g.tick(16); g.push16(0x4305); g.pc = 0x1E64; return;
            }
            0x4305 => {
                g.tick(8); g.a = g.read8(0xFFAE);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4302;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x430D;
                if g.should_yield() { return; }
                continue;
            }
            0x430D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x430E => {
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(16); g.push16(0x4317); g.pc = 0x139A; return;
            }
            0x4317 => {
                g.tick(16); g.push16(0x431A); g.pc = 0x4348; return;
            }
            0x431A => {
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0x4E18);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x4328); g.pc = 0x3E84; return;
            }
            0x4328 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4336;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x432A;
                if g.should_yield() { return; }
                continue;
            }
            0x432A => {
                g.tick(8); g.e = 0x22;
                g.tick(12); g.set_hl(0x4000);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x4334); g.pc = 0x3E84; return;
            }
            0x4334 => {
                g.tick(12);
                g.pc = 0x433C;
                if g.should_yield() { return; }
                continue;
            }
            0x4336 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(16); g.push16(0x433C); g.pc = 0x118B; return;
            }
            0x433C => {
                g.tick(16);
                g.pc = 0x445C;
                return;
            }
            0x4348 => {
                g.tick(12); g.set_hl(0xC3C8);
                g.tick(12); g.set_bc(0x090A);
                g.tick(16); g.push16(0x4351); g.pc = 0x16F0; return;
            }
            0x4351 => {
                g.tick(12); g.set_hl(0xC41A);
                g.tick(12); g.set_de(0x437B);
                g.tick(16); g.push16(0x435A); g.pc = 0x1723; return;
            }
            0x435A => {
                g.tick(12); g.set_hl(0xC3F1);
                g.tick(12); g.set_de(0xCD6D);
                g.tick(16); g.push16(0x4363); g.pc = 0x1723; return;
            }
            0x4363 => {
                g.tick(12); g.a = g.read8(0xCD3F);
                g.tick(12); g.set_hl(0xC434);
                g.tick(16); g.push16(0x436C); g.pc = 0x131B; return;
            }
            0x436C => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(12); g.set_hl(0xC457);
                g.tick(8); g.a = 0x4B;
                g.tick(16); g.push16(0x437A); g.pc = 0x3EB4; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_437a(g: &mut Gb) {
    loop {
        match g.pc {
            0x437A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4390 => {
                g.tick(12); g.set_de(0x5A97);
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x4398); g.pc = 0x36E3; return;
            }
            0x4398 => {
                g.tick(8); g.a = 0x00;
                g.tick(16); g.push16(0x439D); g.pc = 0x3E99; return;
            }
            0x439D => {
                g.tick(12); g.set_hl(0xA188);
                g.tick(12); g.set_de(0xA000);
                g.tick(12); g.set_bc(0x0310);
                g.tick(16); g.push16(0x43A9); g.pc = 0x00B1; return;
            }
            0x43A9 => {
                g.tick(16); g.push16(0x43AC); g.pc = 0x3EA9; return;
            }
            0x43AC => {
                g.tick(12); g.set_de(0x9000);
                g.tick(16); g.push16(0x43B2); g.pc = 0x14C7; return;
            }
            0x43B2 => {
                g.tick(12); g.set_de(0x43B1);
                g.tick(8); g.a = 0x3D;
                g.tick(16); g.push16(0x43BA); g.pc = 0x36E3; return;
            }
            0x43BA => {
                g.tick(8); g.a = 0x03;
                g.tick(16); g.push16(0x43BF); g.pc = 0x3EB4; return;
            }
            0x43BF => {
                g.tick(12); g.set_de(0x9310);
                g.tick(16); g.push16(0x43C5); g.pc = 0x14C7; return;
            }
            0x43C5 => {
                g.tick(8); g.c = 0x01;
                g.pc = 0x43C7;
                if g.should_yield() { return; }
            }
            0x43C7 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC410);
                g.tick(8); g.a = 0x31;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x43D1 => {
                g.tick(12); g.set_hl(0xD746);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x56;
                g.tick(16); g.push16(0x43DB); g.pc = 0x3EB4; return;
            }
            0x43DB => {
                g.tick(12); g.set_hl(0xC3F0);
                g.tick(12); g.set_bc(0x060A);
                g.tick(16); g.push16(0x43E4); g.pc = 0x16F0; return;
            }
            0x43E4 => {
                g.tick(12); g.set_hl(0xC3A5);
                g.tick(12); g.set_bc(0x0209);
                g.tick(16); g.push16(0x43ED); g.pc = 0x16F0; return;
            }
            0x43ED => {
                g.tick(12); g.set_hl(0xC3CF);
                g.tick(12); g.set_de(0xD157);
                g.tick(16); g.push16(0x43F6); g.pc = 0x1723; return;
            }
            0x43F6 => {
                g.tick(12); g.set_hl(0xC419);
                g.tick(12); g.set_de(0x4442);
                g.tick(16); g.push16(0x43FF); g.pc = 0x1723; return;
            }
            0x43FF => {
                g.tick(12); g.set_hl(0xC431);
                g.tick(12); g.set_de(0xDA40);
                g.tick(12); g.set_bc(0x0103);
                g.tick(16); g.push16(0x440B); g.pc = 0x3C5B; return;
            }
            0x440B => {
                g.tick(8); g.write8(g.hl(), 0x6D);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.set_de(0xDA42);
                g.tick(12); g.set_bc(0x8102);
                g.tick(16); g.push16(0x4417); g.pc = 0x3C5B; return;
            }
            0x4417 => {
                g.tick(12); g.set_hl(0xC455);
                g.tick(12); g.set_de(0x444C);
                g.tick(16); g.push16(0x4420); g.pc = 0x1723; return;
            }
            0x4420 => {
                g.tick(12); g.set_hl(0xC46C);
                g.tick(12); g.set_de(0xD346);
                g.tick(8); g.c = 0xA3;
                g.tick(16); g.push16(0x442B); g.pc = 0x13AD; return;
            }
            0x442B => {
                g.tick(12); g.set_hl(0x4452);
                g.tick(16); g.push16(0x4431); g.pc = 0x443A; return;
            }
            0x4431 => {
                g.tick(12); g.set_hl(0x4457);
                g.tick(16); g.push16(0x4437); g.pc = 0x443A; return;
            }
            0x4437 => {
                g.tick(12); g.set_hl(0xCC5D);
                g.pc = 0x443A;
                if g.should_yield() { return; }
            }
            0x443A => {
                g.tick(16); g.push16(0x443D); g.pc = 0x3C36; return;
            }
            0x443D => {
                g.tick(8); g.c = 0x78;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x445C => {
                g.tick(12); g.set_hl(0xCC5B);
                g.tick(12); g.set_bc(0x0010);
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(16); g.push16(0x4468); g.pc = 0x3A74; return;
            }
            0x4468 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCD3F);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(12); g.set_hl(0xCD6D);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x447B => {
                g.tick(8); g.a = 0x0A;
                g.tick(12); g.write8(0xCFC7, g.a);
                g.tick(12); g.write8(0xCFC8, g.a);
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFC6, g.a);
                g.tick(16);
                g.pc = 0x1E96;
                return;
            }
            0x448B => {
                g.tick(12); g.set_de(0x450B);
                g.tick(12); g.set_hl(0x87C0);
                g.tick(12); g.set_bc(0x1C03);
                g.tick(16); g.push16(0x4497); g.pc = 0x15FE; return;
            }
            0x4497 => {
                g.tick(12); g.set_hl(0xCFCA);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = g.read8(0xFF49);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0xE0;
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x44A9); g.pc = 0x3061; return;
            }
            0x44A9 => {
                g.tick(12); g.set_hl(0xC384);
                g.tick(12); g.set_de(0x452B);
                g.tick(16); g.push16(0x44B2); g.pc = 0x455A; return;
            }
            0x44B2 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xCFC6, g.a);
                g.tick(16); g.push16(0x44BA); g.pc = 0x2233; return;
            }
            0x44BA => {
                g.tick(12); g.a = g.read8(0xCFC6);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x44BA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x44C0;
                if g.should_yield() { return; }
                continue;
            }
            0x44C0 => {
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x44C4;
                if g.should_yield() { return; }
            }
            0x44C4 => {
                g.tick(16); g.push16(0x44C7); g.pc = 0x455A; return;
            }
            0x44C7 => {
                g.tick(8); g.a = 0x9E;
                g.tick(16); g.push16(0x44CC); g.pc = 0x2238; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_44cc(g: &mut Gb) {
    loop {
        match g.pc {
            0x44CC => {
                g.tick(8); g.c = 0x1E;
                g.tick(16); g.push16(0x44D1); g.pc = 0x372F; return;
            }
            0x44D1 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x44C4;
                    return;
                }
                g.tick(8);
                g.pc = 0x44D4;
                if g.should_yield() { return; }
                continue;
            }
            0x44D4 => {
                g.tick(12); g.a = g.read8(0xC0EF);
                g.tick(8); g.alu_cp(0x1F);
                g.tick(12); g.write8(0xC0F0, g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x44E6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x44DE;
                if g.should_yield() { return; }
                continue;
            }
            0x44DE => {
                g.tick(16); g.push16(0x44E1); g.pc = 0x2233; return;
            }
            0x44E1 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xC0EF, g.a);
                g.pc = 0x44E6;
                if g.should_yield() { return; }
            }
            0x44E6 => {
                g.tick(8); g.a = 0xE8;
                g.tick(12); g.write8(0xC0EE, g.a);
                g.tick(16); g.push16(0x44EE); g.pc = 0x2238; return;
            }
            0x44EE => {
                g.tick(8); g.d = 0x28;
                g.tick(16); g.push16(0x44F3); g.pc = 0x4547; return;
            }
            0x44F3 => {
                g.tick(12); g.a = g.read8(0xC026);
                g.tick(8); g.alu_cp(0xE8);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x44F3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x44FA;
                if g.should_yield() { return; }
                continue;
            }
            0x44FA => {
                g.tick(8); g.c = 0x20;
                g.tick(16); g.push16(0x44FF); g.pc = 0x372F; return;
            }
            0x44FF => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x4505); g.pc = 0x3061; return;
            }
            0x4505 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x231C;
                return;
            }
            0x4547 => {
                g.tick(8); g.b = 0x08;
                g.pc = 0x4549;
                if g.should_yield() { return; }
            }
            0x4549 => {
                g.tick(8); g.a = g.read8(0xFF49);
                g.tick(4); let v_t = g.d; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x4551); g.pc = 0x3061; return;
            }
            0x4551 => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x4556); g.pc = 0x372F; return;
            }
            0x4556 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4549;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4559;
                if g.should_yield() { return; }
                continue;
            }
            0x4559 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x455A => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4567 => {
                g.tick(16); g.push16(0x456A); g.pc = 0x474F; return;
            }
            0x456A => {
                g.tick(8); g.a = 0xEC;
                g.tick(12); g.write8(0xC104, g.a);
                g.tick(16); g.push16(0x4572); g.pc = 0x3DDB; return;
            }
            0x4572 => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x4576); g.pc = 0x1EBD; return;
            }
            0x4576 => {
                g.tick(12); g.set_hl(0xD732);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45CA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x457F;
                if g.should_yield() { return; }
                continue;
            }
            0x457F => {
                g.tick(8); g.a = 0xA0;
                g.tick(16); g.push16(0x4584); g.pc = 0x2238; return;
            }
            0x4584 => {
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(4, v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45BB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x458C;
                if g.should_yield() { return; }
                continue;
            }
            0x458C => {
                g.tick(16); g.push16(0x458F); g.pc = 0x4605; return;
            }
            0x458F => {
                g.tick(8); g.a = 0xA3;
                g.tick(16); g.push16(0x4594); g.pc = 0x2238; return;
            }
            0x4594 => {
                g.tick(16); g.push16(0x4597); g.pc = 0x47E7; return;
            }
            0x4597 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45B5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x459B;
                if g.should_yield() { return; }
                continue;
            }
            0x459B => {
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x08;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(12); g.set_hl(0xCD48);
                g.tick(16); g.push16(0x45AD); g.pc = 0x4790; return;
            }
            0x45AD => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD430, g.a);
                g.pc = 0x45B2;
                if g.should_yield() { return; }
            }
            0x45B2 => {
                g.tick(16); g.push16(0x45B5); g.pc = 0x216B; return;
            }
            0x45B5 => {
                g.tick(16); g.push16(0x45B8); g.pc = 0x151D; return;
            }
            0x45B8 => {
                g.tick(16);
                g.pc = 0x47D2;
                return;
            }
            0x45BB => {
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x45C0); g.pc = 0x372F; return;
            }
            0x45C0 => {
                g.tick(16); g.push16(0x45C3); g.pc = 0x4605; return;
            }
            0x45C3 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD430, g.a);
                g.tick(12);
                g.pc = 0x45B5;
                if g.should_yield() { return; }
                continue;
            }
            0x45CA => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x45CE); g.pc = 0x4735; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_45ce(g: &mut Gb) {
    loop {
        match g.pc {
            0x45CE => {
                g.tick(8); g.a = 0xA4;
                g.tick(16); g.push16(0x45D3); g.pc = 0x2238; return;
            }
            0x45D3 => {
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x0C;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x08);
                g.tick(12); g.set_de(0x45ED);
                g.tick(16); g.push16(0x45E3); g.pc = 0x470C; return;
            }
            0x45E3 => {
                g.tick(16); g.push16(0x45E6); g.pc = 0x07D7; return;
            }
            0x45E6 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD430, g.a);
                g.tick(12);
                g.pc = 0x45B2;
                return;
            }
            0x45FA => {
                g.tick(4); let v_t = g.b; g.l = v_t;
                g.tick(8); g.write8(g.hl(), 0x60);
                g.tick(8); g.alu_add_hl(g.sp);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(8); g.sp = g.sp.wrapping_sub(1);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4);
                g.pc = 0x4605;
                if g.should_yield() { return; }
            }
            0x4605 => {
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(8); g.a = 0x10;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x3C;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(16); g.push16(0x4611); g.pc = 0x47DF; return;
            }
            0x4611 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x47B5;
                return;
            }
            0x4615 => {
                g.tick(16); g.push16(0x4618); g.pc = 0x1510; return;
            }
            0x4618 => {
                g.tick(16); g.push16(0x461B); g.pc = 0x474F; return;
            }
            0x461B => {
                g.tick(16); g.push16(0x461E); g.pc = 0x47E7; return;
            }
            0x461E => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x464D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4622;
                if g.should_yield() { return; }
                continue;
            }
            0x4622 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x46DB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4626;
                if g.should_yield() { return; }
                continue;
            }
            0x4626 => {
                g.tick(8); g.a = 0x9F;
                g.tick(16); g.push16(0x462B); g.pc = 0x2238; return;
            }
            0x462B => {
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(8); g.a = 0xF0;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0xEC;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(16); g.push16(0x4637); g.pc = 0x47DF; return;
            }
            0x4637 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x463B); g.pc = 0x47B5; return;
            }
            0x463B => {
                g.tick(16); g.push16(0x463E); g.pc = 0x47E7; return;
            }
            0x463E => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4647;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4642;
                if g.should_yield() { return; }
                continue;
            }
            0x4642 => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x4647); g.pc = 0x372F; return;
            }
            0x4647 => {
                g.tick(16); g.push16(0x464A); g.pc = 0x1E96; return;
            }
            0x464A => {
                g.tick(16);
                g.pc = 0x47D2;
                return;
            }
            0x464D => {
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x4652); g.pc = 0x0785; return;
            }
            0x4652 => {
                g.tick(12); g.a = g.read8(0xD731);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x466E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4659;
                if g.should_yield() { return; }
                continue;
            }
            0x4659 => {
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(8); g.a = 0x10;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0xFF;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0xA1);
                g.tick(12); g.set_hl(0xCD48);
                g.tick(16); g.push16(0x466C); g.pc = 0x4790; return;
            }
            0x466C => {
                g.tick(12);
                g.pc = 0x4626;
                if g.should_yield() { return; }
                continue;
            }
            0x466E => {
                g.tick(16); g.push16(0x4671); g.pc = 0x4735; return;
            }
            0x4671 => {
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(8); g.a = 0xFF;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x08;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x0C);
                g.tick(16); g.push16(0x467F); g.pc = 0x470C; return;
            }
            0x467F => {
                g.tick(8); g.a = 0xA4;
                g.tick(16); g.push16(0x4684); g.pc = 0x2238; return;
            }
            0x4684 => {
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x0C;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x0C);
                g.tick(12); g.set_de(0x46AD);
                g.tick(16); g.push16(0x4694); g.pc = 0x470C; return;
            }
            0x4694 => {
                g.tick(8); g.c = 0x28;
                g.tick(16); g.push16(0x4699); g.pc = 0x372F; return;
            }
            0x4699 => {
                g.tick(12); g.set_hl(0xCD3E);
                g.tick(8); g.a = 0x0B;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x08);
                g.tick(12); g.set_de(0x46C5);
                g.tick(16); g.push16(0x46A7); g.pc = 0x470C; return;
            }
            0x46A7 => {
                g.tick(16); g.push16(0x46AA); g.pc = 0x1E96; return;
            }
            0x46AA => {
                g.tick(16);
                g.pc = 0x47D2;
                return;
            }
            0x46DB => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(12); g.a = g.read8(0xC302);
                g.tick(12); g.write8(0xC30A, g.a);
                g.tick(12); g.a = g.read8(0xC306);
                g.tick(12); g.write8(0xC30E, g.a);
                g.tick(8); g.a = 0xA0;
                g.tick(12); g.write8(0xC300, g.a);
                g.tick(12); g.write8(0xC304, g.a);
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x46F9); g.pc = 0x372F; return;
            }
            0x46F9 => {
                g.tick(8); g.a = 0xA0;
                g.tick(12); g.write8(0xC308, g.a);
                g.tick(12); g.write8(0xC30C, g.a);
                g.tick(16); g.push16(0x4704); g.pc = 0x1E96; return;
            }
            0x4704 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16);
                g.pc = 0x47D2;
                return;
            }
            0x470C => {
                g.tick(12); g.a = g.read8(0xCD3F);
                g.tick(8); g.alu_xor(0x01);
                g.tick(12); g.write8(0xCD3F, g.a);
                g.tick(12); g.write8(0xC102, g.a);
                g.tick(16); g.push16(0x471A); g.pc = 0x3DDB; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_471a(g: &mut Gb) {
    loop {
        match g.pc {
            0x471A => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x472B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4721;
                if g.should_yield() { return; }
                continue;
            }
            0x4721 => {
                g.tick(12); g.set_hl(0xC104);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x472B;
                if g.should_yield() { return; }
            }
            0x472B => {
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD3E, g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x470C;
                    return;
                }
                g.tick(8);
                g.pc = 0x4734;
                if g.should_yield() { return; }
                continue;
            }
            0x4734 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4735 => {
                g.tick(12); g.set_de(0x5171);
                g.tick(8); g.b = 0x05;
                g.tick(8); g.c = 0x0C;
                g.tick(12); g.set_hl(0x8000);
                g.tick(16); g.push16(0x4742); g.pc = 0x15FE; return;
            }
            0x4742 => {
                g.tick(12); g.set_de(0x5231);
                g.tick(8); g.b = 0x05;
                g.tick(8); g.c = 0x0C;
                g.tick(12); g.set_hl(0x8800);
                g.tick(16);
                g.pc = 0x15FE;
                return;
            }
            0x474F => {
                g.tick(12); g.a = g.read8(0xC102);
                g.tick(12); g.write8(0xCD50, g.a);
                g.tick(12); g.a = g.read8(0xC104);
                g.tick(12); g.write8(0xCD4F, g.a);
                g.tick(12); g.set_hl(0x4773);
                g.tick(12); g.set_de(0xCD48);
                g.tick(12); g.set_bc(0x0004);
                g.tick(16); g.push16(0x4767); g.pc = 0x00B1; return;
            }
            0x4767 => {
                g.tick(12); g.a = g.read8(0xC102);
                g.tick(12); g.set_hl(0xCD48);
                g.pc = 0x476D;
                if g.should_yield() { return; }
            }
            0x476D => {
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x476D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4771;
                if g.should_yield() { return; }
                continue;
            }
            0x4771 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4777 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xC102, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCD48);
                g.tick(12); g.set_de(0xCD47);
                g.tick(12); g.set_bc(0x0004);
                g.tick(16); g.push16(0x4788); g.pc = 0x00B1; return;
            }
            0x4788 => {
                g.tick(12); g.a = g.read8(0xCD47);
                g.tick(12); g.write8(0xCD4B, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4790 => {
                g.tick(16); g.push16(0x4793); g.pc = 0x4777; return;
            }
            0x4793 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_and(0x03);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x47A3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x479B;
                if g.should_yield() { return; }
                continue;
            }
            0x479B => {
                g.tick(12); g.a = g.read8(0xCD40);
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x47A3); g.pc = 0x2238; return;
                }
                g.tick(12);
                g.pc = 0x47A3;
                if g.should_yield() { return; }
                continue;
            }
            0x47A3 => {
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xCD3F);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x47B0;
                if g.should_yield() { return; }
                continue;
            }
            0x47B0 => {
                g.tick(16); g.push16(0x47B3); g.pc = 0x372F; return;
            }
            0x47B3 => {
                g.tick(12);
                g.pc = 0x4790;
                if g.should_yield() { return; }
                continue;
            }
            0x47B5 => {
                g.tick(16); g.push16(0x47B8); g.pc = 0x4777; return;
            }
            0x47B8 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xC104);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(12); g.write8(0xC104, g.a);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x47C9;
                if g.should_yield() { return; }
                continue;
            }
            0x47C9 => {
                g.tick(12); g.a = g.read8(0xCD3F);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16); g.push16(0x47D0); g.pc = 0x372F; return;
            }
            0x47D0 => {
                g.tick(12);
                g.pc = 0x47B5;
                if g.should_yield() { return; }
                continue;
            }
            0x47D2 => {
                g.tick(12); g.a = g.read8(0xCD4F);
                g.tick(12); g.write8(0xC104, g.a);
                g.tick(12); g.a = g.read8(0xCD50);
                g.tick(12); g.write8(0xC102, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x47DF => {
                g.tick(12); g.a = g.read8(0xCF1A);
                g.tick(8); g.alu_xor(0x01);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x47E7 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x4809);
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x47F0;
                if g.should_yield() { return; }
            }
            0x47F0 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4804;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x47F5;
                if g.should_yield() { return; }
                continue;
            }
            0x47F5 => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x47FE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x47F8;
                if g.should_yield() { return; }
                continue;
            }
            0x47F8 => {
                g.tick(12); g.a = g.read8(0xC45C);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4802;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x47FE;
                if g.should_yield() { return; }
                continue;
            }
            0x47FE => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x47F0;
                if g.should_yield() { return; }
                continue;
            }
            0x4802 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.pc = 0x4804;
                if g.should_yield() { return; }
            }
            0x4804 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCD5B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4816 => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x481B); g.pc = 0x372F; return;
            }
            0x481B => {
                g.tick(12); g.set_hl(0xD735);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x8000);
                g.tick(12); g.set_de(0x4571);
                g.tick(8); g.b = 0x05;
                g.tick(8); g.c = 0x0C;
                g.tick(16); g.push16(0x482D); g.pc = 0x15FE; return;
            }
            0x482D => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.set_hl(0x48C7);
                g.tick(16); g.push16(0x4835); g.pc = 0x57FE; return;
            }
            0x4835 => {
                g.tick(12); g.a = g.read8(0xC102);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x48B7);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_de(0xC39C);
                g.tick(12); g.set_bc(0x0004);
                g.tick(16); g.push16(0x4848); g.pc = 0x00B1; return;
            }
            0x4848 => {
                g.tick(8); g.c = 0x64;
                g.tick(16); g.push16(0x484D); g.pc = 0x372F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_484d(g: &mut Gb) {
    loop {
        match g.pc {
            0x484D => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0x48A8);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4897;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4856;
                if g.should_yield() { return; }
                continue;
            }
            0x4856 => {
                g.tick(8); g.alu_cp(0x02);
                g.tick(12); g.set_hl(0x48AD);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4897;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x485D;
                if g.should_yield() { return; }
                continue;
            }
            0x485D => {
                g.tick(8); g.b = 0x0A;
                g.pc = 0x485F;
                if g.should_yield() { return; }
            }
            0x485F => {
                g.tick(12); g.set_hl(0xC104);
                g.tick(16); g.push16(0x4865); g.pc = 0x48A3; return;
            }
            0x4865 => {
                g.tick(12); g.set_hl(0xC39C);
                g.tick(16); g.push16(0x486B); g.pc = 0x48A3; return;
            }
            0x486B => {
                g.tick(16); g.push16(0x486E); g.pc = 0x3DDB; return;
            }
            0x486E => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x485F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4871;
                if g.should_yield() { return; }
                continue;
            }
            0x4871 => {
                g.tick(12); g.a = g.read8(0xC102);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x487D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4878;
                if g.should_yield() { return; }
                continue;
            }
            0x4878 => {
                g.tick(8); g.a = 0xA0;
                g.tick(12); g.write8(0xC39C, g.a);
                g.pc = 0x487D;
                if g.should_yield() { return; }
            }
            0x487D => {
                g.tick(12); g.set_hl(0xCD4F);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x4C;
                g.tick(16); g.push16(0x4888); g.pc = 0x3EB4; return;
            }
            0x4888 => {
                g.tick(12); g.a = g.read8(0xC102);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4894;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x488F;
                if g.should_yield() { return; }
                continue;
            }
            0x488F => {
                g.tick(8); g.a = 0x44;
                g.tick(12); g.write8(0xC39C, g.a);
                g.pc = 0x4894;
                if g.should_yield() { return; }
            }
            0x4894 => {
                g.tick(12); g.set_hl(0x48B2);
                g.pc = 0x4897;
                if g.should_yield() { return; }
            }
            0x4897 => {
                g.tick(16); g.push16(0x489A); g.pc = 0x3C36; return;
            }
            0x489A => {
                g.tick(12); g.set_hl(0xD735);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x48A2); g.pc = 0x3683; return;
            }
            0x48A2 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x48A3 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_xor(0x01);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x48DF => {
                g.tick(12); g.a = g.read8(0xD713);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_cp(0x10);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x48F6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x48E8;
                if g.should_yield() { return; }
                continue;
            }
            0x48E8 => {
                g.tick(12); g.write8(0xD713, g.a);
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x491B);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xC104, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x48F6 => {
                g.tick(12); g.a = g.read8(0xCFC4);
                g.tick(8); g.alu_cp(0x00);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x48FC;
                if g.should_yield() { return; }
                continue;
            }
            0x48FC => {
                g.tick(16); g.push16(0x48FF); g.pc = 0x231C; return;
            }
            0x48FF => {
                g.tick(16); g.push16(0x4902); g.pc = 0x3DDB; return;
            }
            0x4902 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.write8(0xFFB3, g.a);
                g.tick(8); g.write8(0xFFB2, g.a);
                g.tick(12); g.write8(0xD713, g.a);
                g.tick(12); g.set_hl(0xD735);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x492B => {
                g.tick(8); g.a = 0xE4;
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x4932); g.pc = 0x3061; return;
            }
            0x4932 => {
                g.tick(16); g.push16(0x4935); g.pc = 0x4994; return;
            }
            0x4935 => {
                g.tick(12); g.set_hl(0xC3AC);
                g.tick(12); g.set_bc(0x0707);
                g.tick(16); g.push16(0x493E); g.pc = 0x1692; return;
            }
            0x493E => {
                g.tick(16); g.push16(0x4941); g.pc = 0x3DDB; return;
            }
            0x4941 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.a = 0x91;
                g.tick(12); g.write8(0xCEE9, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(12); g.set_hl(0x58D4);
                g.tick(8); g.b = 0x1E;
                g.tick(16); g.push16(0x4955); g.pc = 0x3E84; return;
            }
            0x4955 => {
                g.tick(8); g.d = 0x80;
                g.tick(16); g.push16(0x495A); g.pc = 0x4547; return;
            }
            0x495A => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x495F); g.pc = 0x372F; return;
            }
            0x495F => {
                g.tick(8); g.a = g.read8(0xFF49);
                g.tick(8);
                let v_r = g.cb_sla(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_sla(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x496A); g.pc = 0x3061; return;
            }
            0x496A => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x495A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x496C;
                if g.should_yield() { return; }
                continue;
            }
            0x496C => {
                g.tick(16); g.push16(0x496F); g.pc = 0x0082; return;
            }
            0x496F => {
                g.tick(16); g.push16(0x4972); g.pc = 0x4994; return;
            }
            0x4972 => {
                g.tick(8); g.b = 0xE4;
                g.pc = 0x4974;
                if g.should_yield() { return; }
            }
            0x4974 => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x4979); g.pc = 0x372F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

