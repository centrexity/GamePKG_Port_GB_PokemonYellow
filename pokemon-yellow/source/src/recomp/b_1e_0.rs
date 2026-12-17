// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x1E (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_1e_4000(g: &mut Gb) {
    loop {
        match g.pc {
            0x4000 => {
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD088, g.a);
                g.tick(12); g.a = g.read8(0xD09C);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xD09B);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD083, g.a);
                g.pc = 0x4012;
                if g.should_yield() { return; }
            }
            0x4012 => {
                g.tick(12); g.a = g.read8(0xD083);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD083, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xDEF4, g.a);
                g.tick(12); g.a = g.read8(0xD08A);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4068;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4024;
                if g.should_yield() { return; }
                continue;
            }
            0x4024 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x40AB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4028;
                if g.should_yield() { return; }
                continue;
            }
            0x4028 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4037;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x402B;
                if g.should_yield() { return; }
                continue;
            }
            0x402B => {
                g.tick(12); g.a = g.read8(0xD081);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD080);
                g.tick(12);
                g.pc = 0x4049;
                if g.should_yield() { return; }
                continue;
            }
            0x4037 => {
                g.tick(12); g.a = g.read8(0xD081);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0x88;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD080);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0xA8;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.pc = 0x4049;
                if g.should_yield() { return; }
            }
            0x4049 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.alu_cp(0x58);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4056;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x404F;
                if g.should_yield() { return; }
                continue;
            }
            0x404F => {
                g.tick(12); g.a = g.read8(0xDEF4);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xDEF4, g.a);
                g.pc = 0x4056;
                if g.should_yield() { return; }
            }
            0x4056 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_add(0x31);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xDEF4);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(16);
                g.pc = 0x40E1;
                if g.should_yield() { return; }
                continue;
            }
            0x4068 => {
                g.tick(12); g.a = g.read8(0xD081);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0x88;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD080);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0xA8;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.alu_cp(0x58);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4087;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4080;
                if g.should_yield() { return; }
                continue;
            }
            0x4080 => {
                g.tick(12); g.a = g.read8(0xDEF4);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xDEF4, g.a);
                g.pc = 0x4087;
                if g.should_yield() { return; }
            }
            0x4087 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_add(0x31);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.b = 0x60;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40A2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4094;
                if g.should_yield() { return; }
                continue;
            }
            0x4094 => {
                g.tick(8); g.alu_cp(0x20);
                g.tick(8); g.b = 0x40;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40A2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x409A;
                if g.should_yield() { return; }
                continue;
            }
            0x409A => {
                g.tick(8); g.alu_cp(0x40);
                g.tick(8); g.b = 0x20;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40A2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40A0;
                if g.should_yield() { return; }
                continue;
            }
            0x40A0 => {
                g.tick(8); g.b = 0x00;
                g.pc = 0x40A2;
                if g.should_yield() { return; }
            }
            0x40A2 => {
                g.tick(12); g.a = g.read8(0xDEF4);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(16);
                g.pc = 0x40E1;
                if g.should_yield() { return; }
                continue;
            }
            0x40AB => {
                g.tick(12); g.a = g.read8(0xD081);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(8); g.alu_add(0x28);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD080);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0xA8;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.alu_cp(0x58);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x40C8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40C1;
                if g.should_yield() { return; }
                continue;
            }
            0x40C1 => {
                g.tick(12); g.a = g.read8(0xDEF4);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xDEF4, g.a);
                g.pc = 0x40C8;
                if g.should_yield() { return; }
            }
            0x40C8 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_add(0x31);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40D8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40D4;
                if g.should_yield() { return; }
                continue;
            }
            0x40D4 => {
                g.tick(8);
                g.a = g.a | 0x20;
                g.tick(12);
                g.pc = 0x40DA;
                if g.should_yield() { return; }
                continue;
            }
            0x40D8 => {
                g.tick(8);
                g.a = g.a & 0xDF;
                g.pc = 0x40DA;
                if g.should_yield() { return; }
            }
            0x40DA => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xDEF4);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.pc = 0x40E1;
                if g.should_yield() { return; }
            }
            0x40E1 => {
                g.tick(12); g.a = g.read8(0xD083);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xD088);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4012;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x40EC;
                if g.should_yield() { return; }
                continue;
            }
            0x40EC => {
                g.tick(12); g.a = g.read8(0xD09D);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x411B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40F3;
                if g.should_yield() { return; }
                continue;
            }
            0x40F3 => {
                g.tick(12); g.a = g.read8(0xD085);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16); g.push16(0x40FA); g.pc = 0x372F; return;
            }
            0x40FA => {
                g.tick(12); g.a = g.read8(0xD09D);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x411B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4101;
                if g.should_yield() { return; }
                continue;
            }
            0x4101 => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4123;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4105;
                if g.should_yield() { return; }
                continue;
            }
            0x4105 => {
                g.tick(12); g.a = g.read8(0xD07B);
                g.tick(8); g.alu_cp(0x2D);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x410F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x410C;
                if g.should_yield() { return; }
                continue;
            }
            0x410C => {
                g.tick(16); g.push16(0x410F); g.pc = 0x4F30; return;
            }
            0x410F => {
                g.tick(12); g.set_hl(0xC300);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD09C, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD09B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x411B => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12); g.write8(0xD09C, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xD09B, g.a);
                g.pc = 0x4123;
                if g.should_yield() { return; }
            }
            0x4123 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4124 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(12); g.write8(0xD08A, g.a);
                g.tick(12); g.a = g.read8(0xD07B);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.h = 0x00;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(12); g.set_de(0x622A);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.pc = 0x4139;
                if g.should_yield() { return; }
            }
            0x4139 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41B4;
                    return;
                }
                g.tick(8);
                g.pc = 0x413E;
                if g.should_yield() { return; }
                continue;
            }
            0x413E => {
                g.tick(8); g.alu_cp(0xC0);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x416D;
                    return;
                }
                g.tick(8);
                g.pc = 0x4142;
                if g.should_yield() { return; }
                continue;
            }
            0x4142 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_de(0x5145);
                g.pc = 0x4146;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_4146(g: &mut Gb) {
    loop {
        match g.pc {
            0x4146 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x414F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x414A;
                if g.should_yield() { return; }
                continue;
            }
            0x414A => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12);
                g.pc = 0x4146;
                if g.should_yield() { return; }
                continue;
            }
            0x414F => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4161;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4154;
                if g.should_yield() { return; }
                continue;
            }
            0x4154 => {
                g.tick(12); g.write8(0xCF07, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x415C); g.pc = 0x59CB; return;
            }
            0x415C => {
                g.tick(16); g.push16(0x415F); g.pc = 0x2238; return;
            }
            0x415F => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x4161;
                if g.should_yield() { return; }
            }
            0x4161 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.set_de(0x41B1);
                g.tick(8); g.push16(g.de());
                g.tick(4); g.pc = g.hl(); return;
            }
            0x416D => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_and(0x3F);
                g.tick(12); g.write8(0xD085, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8);
                let v_r = g.cb_sla(g.c); g.c = v_r;
                g.tick(4); g.op_rla();
                g.tick(8);
                let v_r = g.cb_sla(g.c); g.c = v_r;
                g.tick(4); g.op_rla();
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCF07, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.h = 0x00;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(12); g.set_de(0x6915);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD093, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD094, g.a);
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = g.read8(0xFF48);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCC79);
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(16); g.push16(0x41A2); g.pc = 0x3040; return;
            }
            0x41A2 => {
                g.tick(16); g.push16(0x41A5); g.pc = 0x420B; return;
            }
            0x41A5 => {
                g.tick(16); g.push16(0x41A8); g.pc = 0x41B5; return;
            }
            0x41A8 => {
                g.tick(16); g.push16(0x41AB); g.pc = 0x4EBB; return;
            }
            0x41AB => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(16); g.push16(0x41B1); g.pc = 0x3040; return;
            }
            0x41B1 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x4139;
                return;
            }
            0x41B4 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x41B5 => {
                g.tick(12); g.a = g.read8(0xD094);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.a = g.read8(0xD093);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_and(0x1F);
                g.tick(12); g.write8(0xD086, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_and(0xE0);
                g.tick(8); g.alu_cp(0xA0);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41D4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41CF;
                if g.should_yield() { return; }
                continue;
            }
            0x41CF => {
                g.tick(16); g.push16(0x41D2); g.pc = 0x4203; return;
            }
            0x41D2 => {
                g.tick(12);
                g.pc = 0x41D7;
                if g.should_yield() { return; }
                continue;
            }
            0x41D4 => {
                g.tick(16); g.push16(0x41D7); g.pc = 0x41FB; return;
            }
            0x41D7 => {
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD08A, g.a);
                g.tick(8); g.alu_cp(0x04);
                g.tick(12); g.set_hl(0x0000);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41F0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41E5;
                if g.should_yield() { return; }
                continue;
            }
            0x41E5 => {
                g.tick(12); g.a = g.read8(0xD086);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_bc(0x0003);
                g.pc = 0x41EC;
                if g.should_yield() { return; }
            }
            0x41EC => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41EC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41F0;
                if g.should_yield() { return; }
                continue;
            }
            0x41F0 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD095, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD096, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x41FB => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(4); let v_t = g.b; g.a = v_t;
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4201;
                if g.should_yield() { return; }
                continue;
            }
            0x4201 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4203 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = 0x40;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4209;
                if g.should_yield() { return; }
                continue;
            }
            0x4209 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x420B => {
                g.tick(12); g.a = g.read8(0xD09E);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(12); g.set_hl(0x422B);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_hl(0x8310);
                g.tick(8); g.b = 0x1E;
                g.tick(12); g.a = g.read8(0xD07C);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16);
                g.pc = 0x15FE;
                return;
            }
            0x4567 => {
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.alu_cp(0x01);
                g.tick(12); let v_w = g.alu_add_sp(0x07); g.set_hl(v_w);
                g.tick(12); let v_w = g.alu_add_sp(0x07); g.set_hl(v_w);
                g.tick(8); g.a = g.read8(0xFF0E);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4572;
                if g.should_yield() { return; }
                continue;
            }
            0x4572 => {
                g.tick(8); g.a = 0xC0;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x45C5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4579;
                if g.should_yield() { return; }
                continue;
            }
            0x4579 => {
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4586;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4586;
                if g.should_yield() { return; }
                continue;
            }
            0x4586 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x458C); g.pc = 0xFCC4; return;
                }
                g.tick(12);
                g.pc = 0x458C;
                return;
            }
            0x45C5 => {
                g.tick(4);
                g.tick(4); g.op_rlca();
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x460A;
                    return;
                }
                g.tick(8);
                g.pc = 0x45D2;
                if g.should_yield() { return; }
                continue;
            }
            0x45D2 => {
                g.tick(4);
                g.tick(4); g.op_rlca();
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x45D6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x45D6;
                if g.should_yield() { return; }
                continue;
            }
            0x45D6 => {
                g.tick(4); g.op_rlca();
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(12); g.set_bc(0x0001);
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFFF0);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x45EA;
                if g.should_yield() { return; }
                continue;
            }
            0x45EA => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x45EB;
                if g.should_yield() { return; }
                continue;
            }
            0x45EB => {
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.pc = 0x45ED;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_45ed(g: &mut Gb) {
    loop {
        match g.pc {
            0x45ED => {
                g.tick(4);
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x45F0;
                if g.should_yield() { return; }
                continue;
            }
            0x45F0 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x45F1;
                if g.should_yield() { return; }
                continue;
            }
            0x45F1 => {
                g.tick(8); g.write8(0xFFE0, g.a);
                g.pc = 0x45F3;
                if g.should_yield() { return; }
            }
            0x45F3 => {
                g.tick(8); g.write8(0xFFE0, g.a);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x45F6;
                if g.should_yield() { return; }
                continue;
            }
            0x45F6 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x45F7;
                if g.should_yield() { return; }
                continue;
            }
            0x45F7 => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); g.op_rlca();
                g.tick(12);
                g.pc = 0x461B;
                if g.should_yield() { return; }
                continue;
            }
            0x460A => {
                g.tick(4);
                g.tick(8); g.push16(0x460C); g.pc = 0x0038; return;
            }
            0x460C => {
                g.tick(4);
                g.tick(8); g.push16(0x460E); g.pc = 0x0038; return;
            }
            0x460E => {
                g.tick(4);
                g.tick(8); g.push16(0x4610); g.pc = 0x0038; return;
            }
            0x4610 => {
                g.tick(4);
                g.tick(8); g.push16(0x4612); g.pc = 0x0038; return;
            }
            0x4612 => {
                g.tick(4);
                g.tick(8); g.push16(0x4614); g.pc = 0x0038; return;
            }
            0x4614 => {
                g.tick(4);
                g.pc = 0x4615;
                if g.should_yield() { return; }
            }
            0x4615 => {
                g.tick(8); g.push16(0x4616); g.pc = 0x0038; return;
            }
            0x4616 => {
                g.tick(4);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4661;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4619;
                if g.should_yield() { return; }
                continue;
            }
            0x4619 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4663;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x461B;
                if g.should_yield() { return; }
                continue;
            }
            0x461B => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45ED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x461D;
                if g.should_yield() { return; }
                continue;
            }
            0x461D => {
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45F3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4623;
                if g.should_yield() { return; }
                continue;
            }
            0x4623 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x466D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4625;
                if g.should_yield() { return; }
                continue;
            }
            0x4625 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x466F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4627;
                if g.should_yield() { return; }
                continue;
            }
            0x4627 => {
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rrca();
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4669;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4631;
                if g.should_yield() { return; }
                continue;
            }
            0x4631 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4632;
                if g.should_yield() { return; }
                continue;
            }
            0x4632 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4633;
                if g.should_yield() { return; }
                continue;
            }
            0x4633 => {
                g.tick(8); g.a = g.read8(0xFFF0);
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); g.write8(0xFF00 | (g.c as u16), g.a);
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.c = 0x0A;
                g.tick(8); g.e = 0x12;
                g.tick(8); g.e = 0x12;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4);
                g.tick(8); g.push16(0x4649); g.pc = 0x0038; return;
            }
            0x4649 => {
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_t = g.l; g.alu_and(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x464E;
                return;
            }
            0x4661 => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x4662;
                return;
            }
            0x4663 => {
                g.tick(4);
                g.tick(8); g.push16(0x4665); g.pc = 0x0038; return;
            }
            0x4665 => {
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(4); let v_t = g.l; g.alu_and(v_t);
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.pc = 0x4669;
                if g.should_yield() { return; }
            }
            0x4669 => {
                g.tick(12);
                g.pc = 0x468A;
                return;
            }
            0x466D => {
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.pc = 0x466F;
                if g.should_yield() { return; }
            }
            0x466F => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4673;
                if g.should_yield() { return; }
                continue;
            }
            0x4673 => {
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4675;
                if g.should_yield() { return; }
                continue;
            }
            0x4675 => {
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4677;
                if g.should_yield() { return; }
                continue;
            }
            0x4677 => {
                g.tick(4);
                g.tick(12); g.set_bc(0x4100);
                g.tick(12); g.set_bc(0x1332);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); g.op_rrca();
                g.tick(4); g.do_stop(); g.pc = 0x4682; return;
            }
            0x4682 => {
                g.tick(4); g.do_stop(); g.pc = 0x4684; return;
            }
            0x4684 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x46C5;
                    return;
                }
                g.tick(8);
                g.pc = 0x4686;
                if g.should_yield() { return; }
                continue;
            }
            0x4686 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4687;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_4687(g: &mut Gb) {
    loop {
        match g.pc {
            0x4687 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4689;
                if g.should_yield() { return; }
                continue;
            }
            0x4689 => {
                g.tick(4); g.ime = false; g.ime_delay = 0;
                g.pc = 0x468A;
                if g.should_yield() { return; }
            }
            0x468A => {
                g.tick(4);
                g.tick(8); g.push16(0x468C); g.pc = 0x0008; return;
            }
            0x468C => {
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.ime = false; g.ime_delay = 0;
                g.tick(4); g.op_rrca();
                if g.flag_z() {
                    g.tick(16); g.push16(0x4694); g.pc = 0x303C; return;
                }
                g.tick(12);
                g.pc = 0x4694;
                if g.should_yield() { return; }
                continue;
            }
            0x4694 => {
                g.tick(8); g.a = g.read8(0xFFC0);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4697;
                if g.should_yield() { return; }
                continue;
            }
            0x4697 => {
                g.tick(4); g.ime = false; g.ime_delay = 0;
                g.tick(4); g.op_rrca();
                if g.flag_z() {
                    g.tick(16); g.push16(0x469C); g.pc = 0x303C; return;
                }
                g.tick(12);
                g.pc = 0x469C;
                if g.should_yield() { return; }
                continue;
            }
            0x469C => {
                g.tick(8); g.a = g.read8(0xFFC0);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x469F;
                if g.should_yield() { return; }
                continue;
            }
            0x469F => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); g.op_rlca();
                g.tick(12); g.write8(0x110E, (g.sp & 0xFF) as u8); g.write8(0x110F, (g.sp >> 8) as u8);
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x46F5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x46B1;
                if g.should_yield() { return; }
                continue;
            }
            0x46B1 => {
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(8); g.write8(0xFF10, g.a);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x46B6;
                if g.should_yield() { return; }
                continue;
            }
            0x46B6 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x46B8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x46B8;
                if g.should_yield() { return; }
                continue;
            }
            0x46B8 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); g.op_rlca();
                g.tick(12); g.write8(0x100F, (g.sp & 0xFF) as u8); g.write8(0x1010, (g.sp >> 8) as u8);
                g.tick(4); g.op_rra();
                g.tick(4); g.do_stop(); g.pc = 0x46C5; return;
            }
            0x46C5 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4706;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x46C7;
                if g.should_yield() { return; }
                continue;
            }
            0x46C7 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(16); g.push16(0x46D2); g.pc = 0xF983; return;
            }
            0x46D2 => {
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x46D7;
                if g.should_yield() { return; }
            }
            0x46D7 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(8); g.e = 0x1E;
                g.tick(12); g.set_hl(0x203F);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(8); g.e = 0x1E;
                g.tick(4); g.op_daa();
                g.tick(8); g.alu_add_hl(g.sp);
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(8); g.sp = g.sp.wrapping_sub(1);
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.pc = 0x46F5;
                if g.should_yield() { return; }
            }
            0x46F5 => {
                g.tick(4);
                g.tick(4); g.pc = 0x46F7; g.do_halt(); return;
            }
            0x46F7 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.write8(0xFF60, g.a);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x46D7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4707;
                if g.should_yield() { return; }
                continue;
            }
            0x4706 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4707;
                if g.should_yield() { return; }
                continue;
            }
            0x4707 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.push16(0x470D); g.pc = 0x0038; return;
            }
            0x4835 => {
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_and(v_t);
                g.tick(4); let v_t = g.h; g.alu_cp(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x78);
                g.tick(16); g.sp = g.alu_add_sp(0x38);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x483E;
                if g.should_yield() { return; }
                continue;
            }
            0x483E => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_sub(0xFE);
                g.tick(12); g.sp = 0xA9FF;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.alu_add(0xC6);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4888;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4849;
                if g.should_yield() { return; }
                continue;
            }
            0x4849 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x488A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x484B;
                if g.should_yield() { return; }
                continue;
            }
            0x484B => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x488C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x484D;
                if g.should_yield() { return; }
                continue;
            }
            0x484D => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x488E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x484F;
                if g.should_yield() { return; }
                continue;
            }
            0x484F => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); g.op_rra();
                g.tick(4); g.op_rra();
                g.tick(4); g.op_rra();
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rrca();
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.op_rra();
                g.tick(4); g.do_stop(); g.pc = 0x485A; return;
            }
            0x485A => {
                g.tick(4); g.do_stop(); g.pc = 0x485C; return;
            }
            0x485C => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x489D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x485E;
                if g.should_yield() { return; }
                continue;
            }
            0x485E => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x48DF;
                    return;
                }
                g.tick(8);
                g.pc = 0x4860;
                if g.should_yield() { return; }
                continue;
            }
            0x4860 => {
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(12); let v_w = g.alu_add_sp(0x98); g.set_hl(v_w);
                g.tick(8); g.write8(0xFFE0, g.a);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.pc = 0x4868;
                return;
            }
            0x4883 => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(12); g.set_bc(0x020E);
                g.pc = 0x4888;
                if g.should_yield() { return; }
            }
            0x4888 => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.write8(g.bc(), g.a);
                g.pc = 0x488A;
                if g.should_yield() { return; }
            }
            0x488A => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.pc = 0x488C;
                if g.should_yield() { return; }
            }
            0x488C => {
                g.tick(4); g.op_rlca();
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.pc = 0x488E;
                if g.should_yield() { return; }
            }
            0x488E => {
                g.tick(4); g.op_rlca();
                g.tick(12); g.write8(0x080F, (g.sp & 0xFF) as u8); g.write8(0x0810, (g.sp >> 8) as u8);
                g.tick(4); g.op_rrca();
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); g.op_rlca();
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4899;
                if g.should_yield() { return; }
                continue;
            }
            0x4899 => {
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4);
                g.tick(4);
                g.pc = 0x489D;
                if g.should_yield() { return; }
            }
            0x489D => {
                g.tick(4);
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x48A0;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_48a0(g: &mut Gb) {
    loop {
        match g.pc {
            0x48A0 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x48A1;
                if g.should_yield() { return; }
                continue;
            }
            0x48A1 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4883;
                    return;
                }
                g.tick(8);
                g.pc = 0x48A3;
                if g.should_yield() { return; }
                continue;
            }
            0x48A3 => {
                g.tick(4); g.do_stop(); g.pc = 0x48A5; return;
            }
            0x48A5 => {
                g.tick(8); g.a = g.read8(0xFFF0);
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12); g.write8(0x3808, (g.sp & 0xFF) as u8); g.write8(0x3809, (g.sp >> 8) as u8);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4928;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x48B0;
                if g.should_yield() { return; }
                continue;
            }
            0x48B0 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x48E5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x48B5;
                if g.should_yield() { return; }
                continue;
            }
            0x48B5 => {
                g.tick(4);
                g.tick(4);
                g.tick(12); g.write8(0x0808, (g.sp & 0xFF) as u8); g.write8(0x0809, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x1C1C, (g.sp & 0xFF) as u8); g.write8(0x1C1D, (g.sp >> 8) as u8);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12);
                g.pc = 0x48DB;
                if g.should_yield() { return; }
                continue;
            }
            0x48DB => {
                g.tick(12); g.a = g.read8(0xA246);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.pc = 0x48DF;
                if g.should_yield() { return; }
            }
            0x48DF => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x48E0;
                return;
            }
            0x48E5 => {
                g.tick(4);
                g.tick(4);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4938;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x48E9;
                if g.should_yield() { return; }
                continue;
            }
            0x48E9 => {
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4);
                g.tick(12); g.set_bc(0x013E);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(12); g.set_bc(0x0102);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(12); g.set_bc(0x0102);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(12); g.set_bc(0x0002);
                g.tick(12); g.set_bc(0x0000);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4965;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x491D;
                if g.should_yield() { return; }
                continue;
            }
            0x491D => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(8); g.c = 0x91;
                g.tick(8); g.b = 0x89;
                g.tick(4);
                g.tick(8); g.b = 0x00;
                g.pc = 0x4928;
                if g.should_yield() { return; }
            }
            0x4928 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(12);
                g.pc = 0x4938;
                if g.should_yield() { return; }
                continue;
            }
            0x4938 => {
                g.tick(12); g.set_bc(0x0100);
                g.tick(12); g.set_bc(0x0102);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(8); g.push16(0x4946); g.pc = 0x0038; return;
            }
            0x4946 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rra();
                g.tick(4); g.op_rra();
                g.tick(4); g.op_rra();
                g.tick(4); g.op_rra();
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rrca();
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(8); g.push16(0x495C); g.pc = 0x0038; return;
            }
            0x495C => {
                g.tick(8); g.push16(0x495D); g.pc = 0x0038; return;
            }
            0x495D => {
                g.tick(8); g.push16(0x495E); g.pc = 0x0038; return;
            }
            0x495E => {
                g.tick(8); g.push16(0x495F); g.pc = 0x0038; return;
            }
            0x495F => {
                g.tick(8); g.push16(0x4960); g.pc = 0x0038; return;
            }
            0x4960 => {
                g.tick(8); g.push16(0x4961); g.pc = 0x0038; return;
            }
            0x4961 => {
                g.tick(8); g.push16(0x4962); g.pc = 0x0038; return;
            }
            0x4962 => {
                g.tick(8); g.push16(0x4963); g.pc = 0x0038; return;
            }
            0x4963 => {
                g.tick(8); g.push16(0x4964); g.pc = 0x0038; return;
            }
            0x4964 => {
                g.tick(8); g.push16(0x4965); g.pc = 0x0038; return;
            }
            0x4965 => {
                g.tick(8); g.push16(0x4966); g.pc = 0x0038; return;
            }
            0x4966 => {
                g.tick(8); g.push16(0x4967); g.pc = 0x0038; return;
            }
            0x4967 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(12); g.set_bc(0x0301);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rrca();
                g.tick(8); g.e = 0x1F;
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4);
                g.tick(4);
                g.pc = 0x497D;
                return;
            }
            0x4D97 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x4D9E); g.pc = 0x373E; return;
            }
            0x4D9E => {
                g.tick(16); g.push16(0x4DA1); g.pc = 0x4E5C; return;
            }
            0x4DA1 => {
                g.tick(12); g.a = g.read8(0xD07B);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DC9;
                    return;
                }
                g.tick(8);
                g.pc = 0x4DA7;
                if g.should_yield() { return; }
                continue;
            }
            0x4DA7 => {
                g.tick(8); g.alu_cp(0xC1);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DB2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DAB;
                if g.should_yield() { return; }
                continue;
            }
            0x4DAB => {
                g.tick(12); g.set_de(0x4DC9);
                g.tick(8); g.push16(g.de());
                g.tick(16);
                g.pc = 0x5FB7;
                return;
            }
            0x4DB2 => {
                g.tick(12); g.a = g.read8(0xD354);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DC1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DB9;
                if g.should_yield() { return; }
                continue;
            }
            0x4DB9 => {
                g.tick(16); g.push16(0x4DBC); g.pc = 0x4DDF; return;
            }
            0x4DBC => {
                g.tick(16); g.push16(0x4DBF); g.pc = 0x4124; return;
            }
            0x4DBF => {
                g.tick(12);
                g.pc = 0x4DC6;
                return;
            }
            0x4DC1 => {
                g.tick(8); g.c = 0x1E;
                g.tick(16); g.push16(0x4DC6); g.pc = 0x372F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_4dc6(g: &mut Gb) {
    loop {
        match g.pc {
            0x4DC6 => {
                g.tick(16); g.push16(0x4DC9); g.pc = 0x4DF6; return;
            }
            0x4DC9 => {
                g.tick(16); g.push16(0x4DCC); g.pc = 0x373E; return;
            }
            0x4DCC => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD095, g.a);
                g.tick(12); g.write8(0xD09A, g.a);
                g.tick(12); g.write8(0xD08A, g.a);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCF07, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4DDF => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4DE3;
                if g.should_yield() { return; }
                continue;
            }
            0x4DE3 => {
                g.tick(12); g.a = g.read8(0xD07B);
                g.tick(8); g.alu_cp(0x85);
                g.tick(8); g.b = 0xBF;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DF1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DEC;
                if g.should_yield() { return; }
                continue;
            }
            0x4DEC => {
                g.tick(8); g.alu_cp(0x9C);
                g.tick(8); g.b = 0xBD;
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4DF1;
                if g.should_yield() { return; }
                continue;
            }
            0x4DF1 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xD07B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4DF6 => {
                g.tick(12); g.a = g.read8(0xCC5B);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4DFB;
                if g.should_yield() { return; }
                continue;
            }
            0x4DFB => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x4E08);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); g.pc = g.hl(); return;
            }
            0x4E14 => {
                g.tick(16); g.push16(0x4E17); g.pc = 0x600B; return;
            }
            0x4E17 => {
                g.tick(8); g.b = 0x08;
                g.tick(16);
                g.pc = 0x5283;
                return;
            }
            0x4E1C => {
                g.tick(16); g.push16(0x4E1F); g.pc = 0x600B; return;
            }
            0x4E1F => {
                g.tick(8); g.b = 0x08;
                g.tick(16);
                g.pc = 0x528A;
                return;
            }
            0x4E24 => {
                g.tick(12); g.set_bc(0x0602);
                g.tick(12);
                g.pc = 0x4E3A;
                if g.should_yield() { return; }
                continue;
            }
            0x4E29 => {
                g.tick(16); g.push16(0x4E2C); g.pc = 0x600B; return;
            }
            0x4E2C => {
                g.tick(16);
                g.pc = 0x5421;
                return;
            }
            0x4E2F => {
                g.tick(16); g.push16(0x4E32); g.pc = 0x600B; return;
            }
            0x4E32 => {
                g.tick(8); g.b = 0x02;
                g.tick(16);
                g.pc = 0x528A;
                return;
            }
            0x4E37 => {
                g.tick(12); g.set_bc(0x0302);
                g.pc = 0x4E3A;
                if g.should_yield() { return; }
            }
            0x4E3A => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.bc());
                g.pc = 0x4E3C;
                if g.should_yield() { return; }
            }
            0x4E3C => {
                g.tick(8); g.a = g.read8(0xFF4B);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF4B, g.a);
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x4E46); g.pc = 0x372F; return;
            }
            0x4E46 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E3C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E49;
                if g.should_yield() { return; }
                continue;
            }
            0x4E49 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.pc = 0x4E4A;
                if g.should_yield() { return; }
            }
            0x4E4A => {
                g.tick(8); g.a = g.read8(0xFF4B);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF4B, g.a);
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x4E54); g.pc = 0x372F; return;
            }
            0x4E54 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E4A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E57;
                if g.should_yield() { return; }
                continue;
            }
            0x4E57 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E3A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E5B;
                if g.should_yield() { return; }
                continue;
            }
            0x4E5B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E5C => {
                g.tick(12); g.a = g.read8(0xCF1A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = 0xE4;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E86;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E64;
                if g.should_yield() { return; }
                continue;
            }
            0x4E64 => {
                g.tick(8); g.a = 0xF0;
                g.tick(12); g.write8(0xCC79, g.a);
                g.tick(8); g.b = 0xE4;
                g.tick(12); g.a = g.read8(0xD07B);
                g.tick(8); g.alu_cp(0xAA);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4E78;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E72;
                if g.should_yield() { return; }
                continue;
            }
            0x4E72 => {
                g.tick(8); g.alu_cp(0xAE);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4E78;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E76;
                if g.should_yield() { return; }
                continue;
            }
            0x4E76 => {
                g.tick(8); g.b = 0xF0;
                g.pc = 0x4E78;
                if g.should_yield() { return; }
            }
            0x4E78 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(8); g.a = 0x6C;
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x4E82); g.pc = 0x3040; return;
            }
            0x4E82 => {
                g.tick(16); g.push16(0x4E85); g.pc = 0x3061; return;
            }
            0x4E85 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E86 => {
                g.tick(8); g.a = 0xE4;
                g.tick(12); g.write8(0xCC79, g.a);
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(8); g.a = 0x6C;
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x4E94); g.pc = 0x3040; return;
            }
            0x4E94 => {
                g.tick(16); g.push16(0x4E97); g.pc = 0x3061; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_4e97(g: &mut Gb) {
    loop {
        match g.pc {
            0x4E97 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E98 => {
                g.tick(16); g.push16(0x4E9B); g.pc = 0x36EC; return;
            }
            0x4E9B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x4EA1); g.pc = 0x16DD; return;
            }
            0x4EA1 => {
                g.tick(8); g.h = 0x98;
                g.tick(16); g.push16(0x4EA6); g.pc = 0x4EB1; return;
            }
            0x4EA6 => {
                g.tick(16); g.push16(0x4EA9); g.pc = 0x3DDB; return;
            }
            0x4EA9 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x4EAF); g.pc = 0x36F8; return;
            }
            0x4EAF => {
                g.tick(8); g.h = 0x9C;
                g.pc = 0x4EB1;
                if g.should_yield() { return; }
            }
            0x4EB1 => {
                g.tick(8); g.l = 0x00;
                g.tick(16); g.push16(0x4EB6); g.pc = 0x5FAE; return;
            }
            0x4EB6 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4EBB => {
                g.tick(12); g.a = g.read8(0xCF07);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EC8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EC2;
                if g.should_yield() { return; }
                continue;
            }
            0x4EC2 => {
                g.tick(16); g.push16(0x4EC5); g.pc = 0x59CB; return;
            }
            0x4EC5 => {
                g.tick(16); g.push16(0x4EC8); g.pc = 0x2238; return;
            }
            0x4EC8 => {
                g.tick(12); g.set_hl(0xC300);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD09C, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD09B, g.a);
                g.tick(12); g.a = g.read8(0xD096);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.a = g.read8(0xD095);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.pc = 0x4EDB;
                if g.should_yield() { return; }
            }
            0x4EDB => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x711C);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x7E2D);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD081, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD080, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD09D, g.a);
                g.tick(16); g.push16(0x4F04); g.pc = 0x4000; return;
            }
            0x4F04 => {
                g.tick(16); g.push16(0x4F07); g.pc = 0x4F3F; return;
            }
            0x4F07 => {
                g.tick(12); g.a = g.read8(0xD086);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD086, g.a);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4F0F;
                if g.should_yield() { return; }
                continue;
            }
            0x4F0F => {
                g.tick(12); g.a = g.read8(0xD096);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.a = g.read8(0xD095);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD08A);
                g.tick(8); g.alu_cp(0x04);
                g.tick(12); g.set_bc(0x0003);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F24;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F21;
                if g.should_yield() { return; }
                continue;
            }
            0x4F21 => {
                g.tick(12); g.set_bc(0xFFFD);
                g.pc = 0x4F24;
                if g.should_yield() { return; }
            }
            0x4F24 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD096, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD095, g.a);
                g.tick(16);
                g.pc = 0x4EDB;
                if g.should_yield() { return; }
                continue;
            }
            0x4F30 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x4F37); g.pc = 0x1E64; return;
            }
            0x4F37 => {
                g.tick(16); g.push16(0x4F3A); g.pc = 0x0082; return;
            }
            0x4F3A => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F3F => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xD07B);
                g.tick(12); g.set_hl(0x4F5D);
                g.tick(12); g.set_de(0x0003);
                g.tick(16); g.push16(0x4F4E); g.pc = 0x3DA7; return;
            }
            0x4F4E => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4F59;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F50;
                if g.should_yield() { return; }
                continue;
            }
            0x4F50 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.set_de(0x4F59);
                g.tick(8); g.push16(g.de());
                g.tick(4); g.pc = g.hl(); return;
            }
            0x4F59 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4FA6 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4FB6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FAD;
                if g.should_yield() { return; }
                continue;
            }
            0x4FAD => {
                g.tick(8); g.a = g.read8(0xFF48);
                g.tick(8); g.alu_xor(0x3C);
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(16); g.push16(0x4FB6); g.pc = 0x3040; return;
            }
            0x4FB6 => {
                g.tick(12); g.a = g.read8(0xD086);
                g.tick(8); g.alu_cp(0x0B);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FC2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FBD;
                if g.should_yield() { return; }
                continue;
            }
            0x4FBD => {
                g.tick(8); g.a = 0x91;
                g.tick(16); g.push16(0x4FC2); g.pc = 0x2238; return;
            }
            0x4FC2 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FF6;
                    return;
                }
                g.tick(8);
                g.pc = 0x4FC9;
                if g.should_yield() { return; }
                continue;
            }
            0x4FC9 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.alu_cp(0x10);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4FCF;
                if g.should_yield() { return; }
                continue;
            }
            0x4FCF => {
                g.tick(12); g.a = g.read8(0xD086);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FDD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FD6;
                if g.should_yield() { return; }
                continue;
            }
            0x4FD6 => {
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FDD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FDA;
                if g.should_yield() { return; }
                continue;
            }
            0x4FDA => {
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4FDD;
                if g.should_yield() { return; }
                continue;
            }
            0x4FDD => {
                g.tick(12); g.set_hl(0xC3B1);
                g.tick(12); g.set_de(0x0014);
                g.tick(12); g.set_bc(0x0707);
                g.pc = 0x4FE6;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_4fe6(g: &mut Gb) {
    loop {
        match g.pc {
            0x4FE6 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x4FEB); g.pc = 0x59BE; return;
            }
            0x4FEB => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4FE6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FF1;
                if g.should_yield() { return; }
                continue;
            }
            0x4FF1 => {
                g.tick(8); g.a = 0x08;
                g.tick(8); g.write8(0xFF10, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4FF6 => {
                g.tick(12); g.a = g.read8(0xD086);
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4FFC;
                if g.should_yield() { return; }
                continue;
            }
            0x4FFC => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD086, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5001 => {
                g.tick(12); g.a = g.read8(0xD086);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5012;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5008;
                if g.should_yield() { return; }
                continue;
            }
            0x5008 => {
                g.tick(8); g.a = 0x8C;
                g.tick(16); g.push16(0x500D); g.pc = 0x2238; return;
            }
            0x500D => {
                g.tick(8); g.c = 0x28;
                g.tick(16); g.push16(0x5012); g.pc = 0x372F; return;
            }
            0x5012 => {
                g.tick(12); g.a = g.read8(0xD086);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5017;
                if g.should_yield() { return; }
                continue;
            }
            0x5017 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD3D, g.a);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x501F;
                if g.should_yield() { return; }
                continue;
            }
            0x501F => {
                g.tick(12); g.a = g.read8(0xD095);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD096);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.set_de(0xFFF4);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD095, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD096, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD086, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5039 => {
                g.tick(12); g.a = g.read8(0xD086);
                g.tick(8); g.alu_cp(0x05);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x503F;
                if g.should_yield() { return; }
                continue;
            }
            0x503F => {
                g.tick(8); g.a = 0x93;
                g.tick(16);
                g.pc = 0x2238;
                return;
            }
            0x5044 => {
                g.tick(12); g.a = g.read8(0xD086);
                g.tick(8); g.alu_cp(0x0C);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x504A;
                if g.should_yield() { return; }
                continue;
            }
            0x504A => {
                g.tick(8); g.alu_cp(0x08);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5054;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x504E;
                if g.should_yield() { return; }
                continue;
            }
            0x504E => {
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x522C;
                    return;
                }
                g.tick(12);
                g.pc = 0x5053;
                if g.should_yield() { return; }
                continue;
            }
            0x5053 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5054 => {
                g.tick(8); g.b = 0x01;
                g.tick(8); g.a = 0x24;
                g.tick(16); g.push16(0x505B); g.pc = 0x3EB4; return;
            }
            0x505B => {
                g.tick(8); g.b = 0x01;
                g.tick(8); g.a = 0x21;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x5062 => {
                g.tick(12); g.a = g.read8(0xD086);
                g.tick(8); g.alu_and(0x07);
                if g.flag_z() {
                    g.tick(16); g.push16(0x506A); g.pc = 0x522C; return;
                }
                g.tick(12);
                g.pc = 0x506A;
                if g.should_yield() { return; }
                continue;
            }
            0x506A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x506B => {
                g.tick(12); g.a = g.read8(0xD086);
                g.tick(8); g.alu_and(0x03);
                if g.flag_z() {
                    g.tick(16); g.push16(0x5073); g.pc = 0x522C; return;
                }
                g.tick(12);
                g.pc = 0x5073;
                if g.should_yield() { return; }
                continue;
            }
            0x5073 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5074 => {
                g.tick(12); g.a = g.read8(0xD086);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x506B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x507B;
                if g.should_yield() { return; }
                continue;
            }
            0x507B => {
                g.tick(12); g.set_hl(0xC405);
                g.tick(16);
                g.pc = 0x595D;
                return;
            }
            0x5081 => {
                g.tick(12); g.a = g.read8(0xD086);
                g.tick(8); g.alu_cp(0x0D);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x522C;
                    return;
                }
                g.tick(12);
                g.pc = 0x5089;
                if g.should_yield() { return; }
                continue;
            }
            0x5089 => {
                g.tick(8); g.alu_cp(0x09);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x522C;
                    return;
                }
                g.tick(12);
                g.pc = 0x508E;
                if g.should_yield() { return; }
                continue;
            }
            0x508E => {
                g.tick(8); g.alu_cp(0x05);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x522C;
                    return;
                }
                g.tick(12);
                g.pc = 0x5093;
                if g.should_yield() { return; }
                continue;
            }
            0x5093 => {
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x522C;
                    return;
                }
                g.tick(12);
                g.pc = 0x5098;
                if g.should_yield() { return; }
                continue;
            }
            0x5098 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x50AC => {
                g.tick(12); g.a = g.read8(0xD086);
                g.tick(8); g.alu_cp(0x06);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x50B2;
                if g.should_yield() { return; }
                continue;
            }
            0x50B2 => {
                g.tick(8); g.a = 0x2F;
                g.tick(16);
                g.pc = 0x5968;
                return;
            }
            0x50B7 => {
                g.tick(12); g.a = g.read8(0xD086);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x50BD;
                if g.should_yield() { return; }
                continue;
            }
            0x50BD => {
                g.tick(12); g.set_de(0x50E3);
                g.pc = 0x50C0;
                if g.should_yield() { return; }
            }
            0x50C0 => {
                g.tick(12); g.set_hl(0xC300);
                g.tick(12); g.set_bc(0x0004);
                g.pc = 0x50C6;
                if g.should_yield() { return; }
            }
            0x50C6 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50DB;
                    return;
                }
                g.tick(8);
                g.pc = 0x50CB;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

