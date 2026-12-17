// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x17 (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_17_40b0(g: &mut Gb) {
    loop {
        match g.pc {
            0x40B0 => {
                g.tick(16); g.push16(0x40B3); g.pc = 0x3C29; return;
            }
            0x40B3 => {
                g.tick(12); g.set_hl(0x40BC);
                g.tick(8); g.a = 0x00;
                g.tick(16); g.push16(0x40BB); g.pc = 0x3D93; return;
            }
            0x40BB => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x40C6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x40D4 => {
                g.tick(8); g.a = 0x4B;
                g.tick(12); g.write8(0xD2F6, g.a);
                g.tick(8); g.a = 0x3D;
                g.tick(16); g.push16(0x40DE); g.pc = 0x3EB4; return;
            }
            0x40DE => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD2F6, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x40EF => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF0C, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_hl(0x4102);
                g.tick(12); g.a = g.read8(0xD618);
                g.tick(16); g.push16(0x4101); g.pc = 0x3D93; return;
            }
            0x4101 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4106 => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x410C;
                if g.should_yield() { return; }
                continue;
            }
            0x410C => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x09);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4119;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4113;
                if g.should_yield() { return; }
                continue;
            }
            0x4113 => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x0A);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4119;
                if g.should_yield() { return; }
                continue;
            }
            0x4119 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16);
                g.pc = 0x2817;
                return;
            }
            0x4123 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x412F => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5C1B);
                g.tick(16); g.push16(0x4137); g.pc = 0x3E84; return;
            }
            0x4137 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x413B => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5D2A);
                g.tick(16); g.push16(0x4143); g.pc = 0x3E84; return;
            }
            0x4143 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4147 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5D36);
                g.tick(16); g.push16(0x414F); g.pc = 0x3E84; return;
            }
            0x414F => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4153 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5D80);
                g.tick(16); g.push16(0x415B); g.pc = 0x3E84; return;
            }
            0x415B => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x415F => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5D8C);
                g.tick(16); g.push16(0x4167); g.pc = 0x3E84; return;
            }
            0x4167 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x41C0 => {
                g.tick(16); g.push16(0x41C3); g.pc = 0x3C29; return;
            }
            0x41C3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x41E7 => {
                g.tick(12); g.a = g.read8(0xD471);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x41F6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41EE;
                if g.should_yield() { return; }
                continue;
            }
            0x41EE => {
                g.tick(12); g.set_hl(0x420E);
                g.tick(16); g.push16(0x41F4); g.pc = 0x3C36; return;
            }
            0x41F4 => {
                g.tick(12);
                g.pc = 0x420B;
                if g.should_yield() { return; }
                continue;
            }
            0x41F6 => {
                g.tick(12); g.a = g.read8(0xD46F);
                g.tick(8); g.alu_cp(0x65);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4205;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x41FD;
                if g.should_yield() { return; }
                continue;
            }
            0x41FD => {
                g.tick(12); g.set_hl(0x4218);
                g.tick(16); g.push16(0x4203); g.pc = 0x3C36; return;
            }
            0x4203 => {
                g.tick(12);
                g.pc = 0x420B;
                if g.should_yield() { return; }
                continue;
            }
            0x4205 => {
                g.tick(12); g.set_hl(0x4213);
                g.tick(16); g.push16(0x420B); g.pc = 0x3C36; return;
            }
            0x420B => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4263 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x426D); g.pc = 0x4280; return;
                }
                g.tick(12);
                g.pc = 0x426D;
                if g.should_yield() { return; }
                continue;
            }
            0x426D => {
                g.tick(16); g.push16(0x4270); g.pc = 0x3C29; return;
            }
            0x4270 => {
                g.tick(12); g.set_hl(0x431E);
                g.tick(12); g.set_de(0x42A7);
                g.tick(12); g.a = g.read8(0xD5FB);
                g.tick(16); g.push16(0x427C); g.pc = 0x30FC; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_17_427c(g: &mut Gb) {
    loop {
        match g.pc {
            0x427C => {
                g.tick(12); g.write8(0xD5FB, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4280 => {
                g.tick(12); g.set_hl(0x428A);
                g.tick(12); g.set_de(0x4296);
                g.tick(16); g.push16(0x4289); g.pc = 0x311B; return;
            }
            0x4289 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x429C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xD5FB, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x42BC => {
                g.tick(8); g.a = 0x04;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x42C3); g.pc = 0x2817; return;
            }
            0x42C3 => {
                g.tick(12); g.set_hl(0xD754);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_bc(0xEA01);
                g.tick(16); g.push16(0x42CE); g.pc = 0x3E3F; return;
            }
            0x42CE => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x42DE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42D0;
                if g.should_yield() { return; }
                continue;
            }
            0x42D0 => {
                g.tick(8); g.a = 0x05;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x42D7); g.pc = 0x2817; return;
            }
            0x42D7 => {
                g.tick(12); g.set_hl(0xD754);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x42E5;
                if g.should_yield() { return; }
                continue;
            }
            0x42DE => {
                g.tick(8); g.a = 0x06;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x42E5); g.pc = 0x2817; return;
            }
            0x42E5 => {
                g.tick(12); g.set_hl(0xD355);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD729);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x42F9); g.pc = 0x3EB4; return;
            }
            0x42F9 => {
                g.tick(8); g.a = 0x23;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x4303); g.pc = 0x3EB4; return;
            }
            0x4303 => {
                g.tick(12); g.set_hl(0xD7EA);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD754);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x429C;
                if g.should_yield() { return; }
                continue;
            }
            0x432C => {
                g.tick(12); g.a = g.read8(0xD754);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4347;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4333;
                if g.should_yield() { return; }
                continue;
            }
            0x4333 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x433F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4337;
                if g.should_yield() { return; }
                continue;
            }
            0x4337 => {
                if g.flag_z() {
                    g.tick(16); g.push16(0x433A); g.pc = 0x42BC; return;
                }
                g.tick(12);
                g.pc = 0x433A;
                if g.should_yield() { return; }
                continue;
            }
            0x433A => {
                g.tick(16); g.push16(0x433D); g.pc = 0x2FDE; return;
            }
            0x433D => {
                g.tick(12);
                g.pc = 0x4378;
                if g.should_yield() { return; }
                continue;
            }
            0x433F => {
                g.tick(12); g.set_hl(0x4380);
                g.tick(16); g.push16(0x4345); g.pc = 0x3C36; return;
            }
            0x4345 => {
                g.tick(12);
                g.pc = 0x4378;
                if g.should_yield() { return; }
                continue;
            }
            0x4347 => {
                g.tick(12); g.set_hl(0x437B);
                g.tick(16); g.push16(0x434D); g.pc = 0x3C36; return;
            }
            0x434D => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x4399);
                g.tick(12); g.set_de(0x4399);
                g.tick(16); g.push16(0x435D); g.pc = 0x32F0; return;
            }
            0x435D => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x4365); g.pc = 0x3306; return;
            }
            0x4365 => {
                g.tick(16); g.push16(0x4368); g.pc = 0x3273; return;
            }
            0x4368 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD05B, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD5FB, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.pc = 0x4378;
                if g.should_yield() { return; }
            }
            0x4378 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x43A4 => {
                g.tick(12); g.set_hl(0x431E);
                g.tick(16); g.push16(0x43AA); g.pc = 0x3168; return;
            }
            0x43AA => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x43BD => {
                g.tick(12); g.a = g.read8(0xD729);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x43F1;
                    return;
                }
                g.tick(8);
                g.pc = 0x43C4;
                if g.should_yield() { return; }
                continue;
            }
            0x43C4 => {
                g.tick(12); g.set_hl(0x4403);
                g.tick(16); g.push16(0x43CA); g.pc = 0x3C36; return;
            }
            0x43CA => {
                g.tick(16); g.push16(0x43CD); g.pc = 0x35EF; return;
            }
            0x43CD => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x43E3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x43D3;
                if g.should_yield() { return; }
                continue;
            }
            0x43D3 => {
                g.tick(12); g.a = g.read8(0xD471);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x43FA;
                    return;
                }
                g.tick(12);
                g.pc = 0x43DB;
                if g.should_yield() { return; }
                continue;
            }
            0x43DB => {
                g.tick(12); g.set_hl(0x4408);
                g.tick(16); g.push16(0x43E1); g.pc = 0x3C36; return;
            }
            0x43E1 => {
                g.tick(12);
                g.pc = 0x43E9;
                return;
            }
            0x43E3 => {
                g.tick(12); g.set_hl(0x4412);
                g.tick(16); g.push16(0x43E9); g.pc = 0x3C36; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_17_43e9(g: &mut Gb) {
    loop {
        match g.pc {
            0x43E9 => {
                g.tick(12); g.set_hl(0x440D);
                g.tick(16); g.push16(0x43EF); g.pc = 0x3C36; return;
            }
            0x43EF => {
                g.tick(12);
                g.pc = 0x43F7;
                if g.should_yield() { return; }
                continue;
            }
            0x43F1 => {
                g.tick(12); g.set_hl(0x4417);
                g.tick(16); g.push16(0x43F7); g.pc = 0x3C36; return;
            }
            0x43F7 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x43FA => {
                g.tick(12); g.set_hl(0x441C);
                g.tick(16); g.push16(0x4400); g.pc = 0x3C36; return;
            }
            0x4400 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x447A => {
                g.tick(12); g.set_hl(0xD492);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x4482); g.pc = 0x2156; return;
            }
            0x4482 => {
                g.tick(16); g.push16(0x4485); g.pc = 0x3C29; return;
            }
            0x4485 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4499 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5DA4);
                g.tick(16); g.push16(0x44A1); g.pc = 0x3E84; return;
            }
            0x44A1 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x44A6 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5D98);
                g.tick(16); g.push16(0x44AE); g.pc = 0x3E84; return;
            }
            0x44AE => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x44B2 => {
                g.tick(12); g.set_hl(0x4F12);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x44BA); g.pc = 0x3E84; return;
            }
            0x44BA => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4501 => {
                g.tick(16); g.push16(0x4504); g.pc = 0x2156; return;
            }
            0x4504 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x451E => {
                g.tick(12); g.set_hl(0x4F12);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x4526); g.pc = 0x3E84; return;
            }
            0x4526 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4583 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x458D); g.pc = 0x45A0; return;
                }
                g.tick(12);
                g.pc = 0x458D;
                if g.should_yield() { return; }
                continue;
            }
            0x458D => {
                g.tick(16); g.push16(0x4590); g.pc = 0x3C29; return;
            }
            0x4590 => {
                g.tick(12); g.set_hl(0x4628);
                g.tick(12); g.set_de(0x45C8);
                g.tick(12); g.a = g.read8(0xD5FC);
                g.tick(16); g.push16(0x459C); g.pc = 0x30FC; return;
            }
            0x459C => {
                g.tick(12); g.write8(0xD5FC, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x45A0 => {
                g.tick(12); g.set_hl(0x45A9);
                g.tick(12); g.set_de(0x45B7);
                g.tick(16);
                g.pc = 0x311B;
                return;
            }
            0x45BD => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xD5FC, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x45DD => {
                g.tick(8); g.a = 0x05;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x45E4); g.pc = 0x2817; return;
            }
            0x45E4 => {
                g.tick(12); g.set_hl(0xD75D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_bc(0xD301);
                g.tick(16); g.push16(0x45EF); g.pc = 0x3E3F; return;
            }
            0x45EF => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x45FF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x45F1;
                if g.should_yield() { return; }
                continue;
            }
            0x45F1 => {
                g.tick(8); g.a = 0x06;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x45F8); g.pc = 0x2817; return;
            }
            0x45F8 => {
                g.tick(12); g.set_hl(0xD75D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x4606;
                if g.should_yield() { return; }
                continue;
            }
            0x45FF => {
                g.tick(8); g.a = 0x07;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4606); g.pc = 0x2817; return;
            }
            0x4606 => {
                g.tick(12); g.set_hl(0xD355);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD729);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD75D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x45BD;
                if g.should_yield() { return; }
                continue;
            }
            0x4642 => {
                g.tick(12); g.a = g.read8(0xD75D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x465D;
                    return;
                }
                g.tick(8);
                g.pc = 0x4649;
                if g.should_yield() { return; }
                continue;
            }
            0x4649 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4655;
                    return;
                }
                g.tick(8);
                g.pc = 0x464D;
                if g.should_yield() { return; }
                continue;
            }
            0x464D => {
                if g.flag_z() {
                    g.tick(16); g.push16(0x4650); g.pc = 0x45DD; return;
                }
                g.tick(12);
                g.pc = 0x4650;
                if g.should_yield() { return; }
                continue;
            }
            0x4650 => {
                g.tick(16); g.push16(0x4653); g.pc = 0x2FDE; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_17_4653(g: &mut Gb) {
    loop {
        match g.pc {
            0x4653 => {
                g.tick(12);
                g.pc = 0x468B;
                if g.should_yield() { return; }
                continue;
            }
            0x4655 => {
                g.tick(12); g.set_hl(0x4693);
                g.tick(16); g.push16(0x465B); g.pc = 0x3C36; return;
            }
            0x465B => {
                g.tick(12);
                g.pc = 0x468B;
                if g.should_yield() { return; }
                continue;
            }
            0x465D => {
                g.tick(12); g.set_hl(0x468E);
                g.tick(16); g.push16(0x4663); g.pc = 0x3C36; return;
            }
            0x4663 => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x46A8);
                g.tick(12); g.set_de(0x46A8);
                g.tick(16); g.push16(0x4673); g.pc = 0x32F0; return;
            }
            0x4673 => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x467B); g.pc = 0x3306; return;
            }
            0x467B => {
                g.tick(16); g.push16(0x467E); g.pc = 0x3273; return;
            }
            0x467E => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD05B, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD5FC, g.a);
                g.pc = 0x468B;
                if g.should_yield() { return; }
            }
            0x468B => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x46AE => {
                g.tick(12); g.set_hl(0x4628);
                g.tick(16); g.push16(0x46B4); g.pc = 0x3168; return;
            }
            0x46B4 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x46C7 => {
                g.tick(12); g.set_hl(0x4634);
                g.tick(16); g.push16(0x46CD); g.pc = 0x3168; return;
            }
            0x46CD => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x46E0 => {
                g.tick(12); g.a = g.read8(0xD75D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x46EF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x46E7;
                if g.should_yield() { return; }
                continue;
            }
            0x46E7 => {
                g.tick(12); g.set_hl(0x46F8);
                g.tick(16); g.push16(0x46ED); g.pc = 0x3C36; return;
            }
            0x46ED => {
                g.tick(12);
                g.pc = 0x46F5;
                if g.should_yield() { return; }
                continue;
            }
            0x46EF => {
                g.tick(12); g.set_hl(0x46FD);
                g.tick(16); g.push16(0x46F5); g.pc = 0x3C36; return;
            }
            0x46F5 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4763 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x47A8 => {
                g.tick(16); g.push16(0x47AB); g.pc = 0x2156; return;
            }
            0x47AB => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x47C5 => {
                g.tick(12); g.set_hl(0x4F12);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x47CD); g.pc = 0x3E84; return;
            }
            0x47CD => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x480E => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x4871 => {
                g.tick(16); g.push16(0x4874); g.pc = 0x2156; return;
            }
            0x4874 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x488E => {
                g.tick(12); g.set_hl(0x4F12);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x4896); g.pc = 0x3E84; return;
            }
            0x4896 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x48D7 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x491C => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(8); g.push16(g.hl());
                if !g.flag_z() {
                    g.tick(16); g.push16(0x4927); g.pc = 0x4942; return;
                }
                g.tick(12);
                g.pc = 0x4927;
                if g.should_yield() { return; }
                continue;
            }
            0x4927 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x492F); g.pc = 0x4963; return;
                }
                g.tick(12);
                g.pc = 0x492F;
                if g.should_yield() { return; }
                continue;
            }
            0x492F => {
                g.tick(16); g.push16(0x4932); g.pc = 0x3C29; return;
            }
            0x4932 => {
                g.tick(12); g.set_hl(0x49EE);
                g.tick(12); g.set_de(0x498B);
                g.tick(12); g.a = g.read8(0xD5FD);
                g.tick(16); g.push16(0x493E); g.pc = 0x30FC; return;
            }
            0x493E => {
                g.tick(12); g.write8(0xD5FD, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4942 => {
                g.tick(12); g.set_hl(0x494B);
                g.tick(12); g.set_de(0x495A);
                g.tick(16);
                g.pc = 0x311B;
                return;
            }
            0x4963 => {
                g.tick(12); g.a = g.read8(0xD772);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x496E;
                    return;
                }
                g.tick(8);
                g.pc = 0x496A;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_17_496a(g: &mut Gb) {
    loop {
        match g.pc {
            0x496A => {
                g.tick(8); g.a = 0x24;
                g.tick(12);
                g.pc = 0x4975;
                if g.should_yield() { return; }
                continue;
            }
            0x496E => {
                g.tick(8); g.a = 0xAD;
                g.tick(16); g.push16(0x4973); g.pc = 0x2238; return;
            }
            0x4973 => {
                g.tick(8); g.a = 0x05;
                g.pc = 0x4975;
                if g.should_yield() { return; }
            }
            0x4975 => {
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0202);
                g.tick(8); g.a = 0x17;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x4980 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xD5FD, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x49A0 => {
                g.tick(8); g.a = 0x06;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x49A7); g.pc = 0x2817; return;
            }
            0x49A7 => {
                g.tick(12); g.set_hl(0xD772);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_bc(0xE001);
                g.tick(16); g.push16(0x49B2); g.pc = 0x3E3F; return;
            }
            0x49B2 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x49C2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x49B4;
                if g.should_yield() { return; }
                continue;
            }
            0x49B4 => {
                g.tick(8); g.a = 0x07;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x49BB); g.pc = 0x2817; return;
            }
            0x49BB => {
                g.tick(12); g.set_hl(0xD772);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x49C9;
                if g.should_yield() { return; }
                continue;
            }
            0x49C2 => {
                g.tick(8); g.a = 0x08;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x49C9); g.pc = 0x2817; return;
            }
            0x49C9 => {
                g.tick(12); g.set_hl(0xD355);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD729);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD772);
                g.tick(8); g.alu_or(0x1C);
                g.tick(12); g.write8(0xD772, g.a);
                g.tick(16);
                g.pc = 0x4980;
                if g.should_yield() { return; }
                continue;
            }
            0x4A14 => {
                g.tick(12); g.a = g.read8(0xD772);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A2F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A1B;
                if g.should_yield() { return; }
                continue;
            }
            0x4A1B => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A27;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A1F;
                if g.should_yield() { return; }
                continue;
            }
            0x4A1F => {
                if g.flag_z() {
                    g.tick(16); g.push16(0x4A22); g.pc = 0x49A0; return;
                }
                g.tick(12);
                g.pc = 0x4A22;
                if g.should_yield() { return; }
                continue;
            }
            0x4A22 => {
                g.tick(16); g.push16(0x4A25); g.pc = 0x2FDE; return;
            }
            0x4A25 => {
                g.tick(12);
                g.pc = 0x4A60;
                if g.should_yield() { return; }
                continue;
            }
            0x4A27 => {
                g.tick(12); g.set_hl(0x4A68);
                g.tick(16); g.push16(0x4A2D); g.pc = 0x3C36; return;
            }
            0x4A2D => {
                g.tick(12);
                g.pc = 0x4A60;
                if g.should_yield() { return; }
                continue;
            }
            0x4A2F => {
                g.tick(12); g.set_hl(0x4A63);
                g.tick(16); g.push16(0x4A35); g.pc = 0x3C36; return;
            }
            0x4A35 => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x4A81);
                g.tick(12); g.set_de(0x4A81);
                g.tick(16); g.push16(0x4A45); g.pc = 0x32F0; return;
            }
            0x4A45 => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x4A4D); g.pc = 0x3306; return;
            }
            0x4A4D => {
                g.tick(16); g.push16(0x4A50); g.pc = 0x3273; return;
            }
            0x4A50 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD05B, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD5FD, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.pc = 0x4A60;
                if g.should_yield() { return; }
            }
            0x4A60 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4A87 => {
                g.tick(12); g.set_hl(0x49EE);
                g.tick(16); g.push16(0x4A8D); g.pc = 0x3168; return;
            }
            0x4A8D => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4AA0 => {
                g.tick(12); g.set_hl(0x49FA);
                g.tick(16); g.push16(0x4AA6); g.pc = 0x3168; return;
            }
            0x4AA6 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4AB9 => {
                g.tick(12); g.set_hl(0x4A06);
                g.tick(16); g.push16(0x4ABF); g.pc = 0x3168; return;
            }
            0x4ABF => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4AD2 => {
                g.tick(12); g.a = g.read8(0xD729);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4AE1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4AD9;
                if g.should_yield() { return; }
                continue;
            }
            0x4AD9 => {
                g.tick(12); g.set_hl(0x4AEA);
                g.tick(16); g.push16(0x4ADF); g.pc = 0x3C36; return;
            }
            0x4ADF => {
                g.tick(12);
                g.pc = 0x4AE7;
                if g.should_yield() { return; }
                continue;
            }
            0x4AE1 => {
                g.tick(12); g.set_hl(0x4AEF);
                g.tick(16); g.push16(0x4AE7); g.pc = 0x3C36; return;
            }
            0x4AE7 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_17_4b67(g: &mut Gb) {
    loop {
        match g.pc {
            0x4B67 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x4B79 => {
                g.tick(12); g.a = g.read8(0xD7AE);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BC1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B80;
                if g.should_yield() { return; }
                continue;
            }
            0x4B80 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_hl(0x4BCA);
                g.tick(16); g.push16(0x4B8B); g.pc = 0x3C36; return;
            }
            0x4B8B => {
                g.tick(8); g.b = 0x33;
                g.tick(16); g.push16(0x4B90); g.pc = 0x3422; return;
            }
            0x4B90 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BC7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B92;
                if g.should_yield() { return; }
                continue;
            }
            0x4B92 => {
                g.tick(12); g.set_hl(0x4BCF);
                g.tick(16); g.push16(0x4B98); g.pc = 0x3C36; return;
            }
            0x4B98 => {
                g.tick(12); g.set_bc(0xE701);
                g.tick(16); g.push16(0x4B9E); g.pc = 0x3E3F; return;
            }
            0x4B9E => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4BB9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BA0;
                if g.should_yield() { return; }
                continue;
            }
            0x4BA0 => {
                g.tick(12); g.set_hl(0x4BD4);
                g.tick(16); g.push16(0x4BA6); g.pc = 0x3C36; return;
            }
            0x4BA6 => {
                g.tick(8); g.a = 0x33;
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(8); g.b = 0x05;
                g.tick(12); g.set_hl(0x7DBB);
                g.tick(16); g.push16(0x4BB2); g.pc = 0x3E84; return;
            }
            0x4BB2 => {
                g.tick(12); g.set_hl(0xD7AE);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x4BC7;
                if g.should_yield() { return; }
                continue;
            }
            0x4BB9 => {
                g.tick(12); g.set_hl(0x4BE4);
                g.tick(16); g.push16(0x4BBF); g.pc = 0x3C36; return;
            }
            0x4BBF => {
                g.tick(12);
                g.pc = 0x4BC7;
                if g.should_yield() { return; }
                continue;
            }
            0x4BC1 => {
                g.tick(12); g.set_hl(0x4BDF);
                g.tick(16); g.push16(0x4BC7); g.pc = 0x3C36; return;
            }
            0x4BC7 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4BFA => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                g.tick(12); g.set_hl(0x4C12);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C07;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C04;
                if g.should_yield() { return; }
                continue;
            }
            0x4C04 => {
                g.tick(12); g.set_hl(0x4C0D);
                g.pc = 0x4C07;
                if g.should_yield() { return; }
            }
            0x4C07 => {
                g.tick(16); g.push16(0x4C0A); g.pc = 0x3C36; return;
            }
            0x4C0A => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4C53 => {
                g.tick(16); g.push16(0x4C56); g.pc = 0x3C29; return;
            }
            0x4C56 => {
                g.tick(12); g.set_hl(0x4D09);
                g.tick(12); g.set_de(0x4C71);
                g.tick(12); g.a = g.read8(0xD641);
                g.tick(16); g.push16(0x4C62); g.pc = 0x30FC; return;
            }
            0x4C62 => {
                g.tick(12); g.write8(0xD641, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D3B => {
                g.tick(12); g.a = g.read8(0xD7B0);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4D73;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4D43;
                if g.should_yield() { return; }
                continue;
            }
            0x4D43 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4D7B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4D48;
                if g.should_yield() { return; }
                continue;
            }
            0x4D48 => {
                g.tick(12); g.set_hl(0x4D84);
                g.tick(16); g.push16(0x4D4E); g.pc = 0x3C36; return;
            }
            0x4D4E => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x4D89);
                g.tick(12); g.set_de(0x4D89);
                g.tick(16); g.push16(0x4D5E); g.pc = 0x32F0; return;
            }
            0x4D5E => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x4D66); g.pc = 0x3306; return;
            }
            0x4D66 => {
                g.tick(16); g.push16(0x4D69); g.pc = 0x3273; return;
            }
            0x4D69 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD641, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(12);
                g.pc = 0x4D81;
                if g.should_yield() { return; }
                continue;
            }
            0x4D73 => {
                g.tick(12); g.set_hl(0x4D93);
                g.tick(16); g.push16(0x4D79); g.pc = 0x3C36; return;
            }
            0x4D79 => {
                g.tick(12);
                g.pc = 0x4D81;
                if g.should_yield() { return; }
                continue;
            }
            0x4D7B => {
                g.tick(12); g.set_hl(0x4D8E);
                g.tick(16); g.push16(0x4D81); g.pc = 0x3C36; return;
            }
            0x4D81 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4D99 => {
                g.tick(12); g.set_hl(0x4D09);
                g.tick(16); g.push16(0x4D9F); g.pc = 0x3168; return;
            }
            0x4D9F => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4DB2 => {
                g.tick(12); g.set_hl(0x4D15);
                g.tick(16); g.push16(0x4DB8); g.pc = 0x3168; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_17_4db8(g: &mut Gb) {
    loop {
        match g.pc {
            0x4DB8 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4DCB => {
                g.tick(12); g.set_hl(0x4D21);
                g.tick(16); g.push16(0x4DD1); g.pc = 0x3168; return;
            }
            0x4DD1 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4DE4 => {
                g.tick(12); g.set_hl(0x4D2D);
                g.tick(16); g.push16(0x4DEA); g.pc = 0x3168; return;
            }
            0x4DEA => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4DFD => {
                g.tick(12); g.a = g.read8(0xD7B0);
                g.tick(8); g.alu_and(0xC0);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E0C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E04;
                if g.should_yield() { return; }
                continue;
            }
            0x4E04 => {
                g.tick(12); g.set_hl(0x4E8C);
                g.tick(16); g.push16(0x4E0A); g.pc = 0x3C36; return;
            }
            0x4E0A => {
                g.tick(12);
                g.pc = 0x4E3C;
                if g.should_yield() { return; }
                continue;
            }
            0x4E0C => {
                g.tick(8); g.a = 0x2B;
                g.tick(16); g.push16(0x4E11); g.pc = 0x347D; return;
            }
            0x4E11 => {
                g.tick(12); g.set_hl(0x4E3F);
                g.tick(16); g.push16(0x4E17); g.pc = 0x3C36; return;
            }
            0x4E17 => {
                g.tick(16); g.push16(0x4E1A); g.pc = 0x35EF; return;
            }
            0x4E1A => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E3C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E20;
                if g.should_yield() { return; }
                continue;
            }
            0x4E20 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.c = 0x1E;
                g.tick(16); g.push16(0x4E29); g.pc = 0x3E59; return;
            }
            0x4E29 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4E3C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E2B;
                if g.should_yield() { return; }
                continue;
            }
            0x4E2B => {
                g.tick(8); g.a = 0x4A;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x4E35); g.pc = 0x3EB4; return;
            }
            0x4E35 => {
                g.tick(12); g.set_hl(0xD7B0);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.pc = 0x4E3C;
                if g.should_yield() { return; }
            }
            0x4E3C => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4E45 => {
                g.tick(12); g.a = g.read8(0xD7B0);
                g.tick(8); g.alu_and(0xC0);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E54;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E4C;
                if g.should_yield() { return; }
                continue;
            }
            0x4E4C => {
                g.tick(12); g.set_hl(0x4E8C);
                g.tick(16); g.push16(0x4E52); g.pc = 0x3C36; return;
            }
            0x4E52 => {
                g.tick(12);
                g.pc = 0x4E84;
                if g.should_yield() { return; }
                continue;
            }
            0x4E54 => {
                g.tick(8); g.a = 0x2C;
                g.tick(16); g.push16(0x4E59); g.pc = 0x347D; return;
            }
            0x4E59 => {
                g.tick(12); g.set_hl(0x4E87);
                g.tick(16); g.push16(0x4E5F); g.pc = 0x3C36; return;
            }
            0x4E5F => {
                g.tick(16); g.push16(0x4E62); g.pc = 0x35EF; return;
            }
            0x4E62 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E84;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E68;
                if g.should_yield() { return; }
                continue;
            }
            0x4E68 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.c = 0x1E;
                g.tick(16); g.push16(0x4E71); g.pc = 0x3E59; return;
            }
            0x4E71 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4E84;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E73;
                if g.should_yield() { return; }
                continue;
            }
            0x4E73 => {
                g.tick(12); g.set_hl(0xD7B0);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x4B;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x4E84); g.pc = 0x3EB4; return;
            }
            0x4E84 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4F03 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x4F0D); g.pc = 0x4F20; return;
                }
                g.tick(12);
                g.pc = 0x4F0D;
                if g.should_yield() { return; }
                continue;
            }
            0x4F0D => {
                g.tick(16); g.push16(0x4F10); g.pc = 0x3C29; return;
            }
            0x4F10 => {
                g.tick(12); g.set_hl(0x4FB9);
                g.tick(12); g.set_de(0x4F49);
                g.tick(12); g.a = g.read8(0xD65B);
                g.tick(16); g.push16(0x4F1C); g.pc = 0x30FC; return;
            }
            0x4F1C => {
                g.tick(12); g.write8(0xD65B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F20 => {
                g.tick(12); g.set_hl(0x4F29);
                g.tick(12); g.set_de(0x4F36);
                g.tick(16);
                g.pc = 0x311B;
                return;
            }
            0x4F3E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xD65B, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F5E => {
                g.tick(8); g.a = 0x0A;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4F65); g.pc = 0x2817; return;
            }
            0x4F65 => {
                g.tick(12); g.set_hl(0xD7B2);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(12); g.set_bc(0xF601);
                g.tick(16); g.push16(0x4F70); g.pc = 0x3E3F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_17_4f6e(g: &mut Gb) {
    loop {
        match g.pc {
            0x4F6E => {
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(8); g.a = 0x30;
                g.tick(8); g.c = 0x3E;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4F79); g.pc = 0x2817; return;
            }
            0x4F70 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4F80;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F72;
                if g.should_yield() { return; }
                continue;
            }
            0x4F72 => {
                g.tick(8); g.a = 0x0B;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4F79); g.pc = 0x2817; return;
            }
            0x4F79 => {
                g.tick(12); g.set_hl(0xD7B2);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x4F87;
                if g.should_yield() { return; }
                continue;
            }
            0x4F80 => {
                g.tick(8); g.a = 0x0C;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4F87); g.pc = 0x2817; return;
            }
            0x4F87 => {
                g.tick(12); g.set_hl(0xD355);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD729);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD7B2);
                g.tick(8); g.alu_or(0xFC);
                g.tick(12); g.write8(0xD7B2, g.a);
                g.tick(12); g.set_hl(0xD7B3);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x4F3E;
                return;
            }
            0x4FB6 => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); g.write8(g.bc(), g.a);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4F6E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4FBC;
                if g.should_yield() { return; }
                continue;
            }
            0x4FBC => {
                g.tick(8); g.push16(0x4FBD); g.pc = 0x0010; return;
            }
            0x4FBD => {
                g.tick(8); g.alu_and(0x50);
                g.tick(8); g.a = g.read8(0xFF50);
                g.pc = 0x4FC1;
                return;
            }
            0x5002 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4FB6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5004;
                if g.should_yield() { return; }
                continue;
            }
            0x5004 => {
                g.tick(8); g.push16(0x5005); g.pc = 0x0010; return;
            }
            0x5005 => {
                g.tick(4);
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.tick(8); g.push16(0x500E); g.pc = 0x0038; return;
            }
            0x500E => {
                g.tick(12); g.write8(0xB2FA, (g.sp & 0xFF) as u8); g.write8(0xB2FB, (g.sp >> 8) as u8);
                g.tick(8); g.push16(0x5012); g.pc = 0x0010; return;
            }
            0x500F => {
                g.tick(12); g.a = g.read8(0xD7B2);
                g.pc = 0x5012;
                if g.should_yield() { return; }
            }
            0x5012 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x502A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5016;
                if g.should_yield() { return; }
                continue;
            }
            0x5016 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5022;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x501A;
                if g.should_yield() { return; }
                continue;
            }
            0x501A => {
                if g.flag_z() {
                    g.tick(16); g.push16(0x501D); g.pc = 0x4F5E; return;
                }
                g.tick(12);
                g.pc = 0x501D;
                if g.should_yield() { return; }
                continue;
            }
            0x501D => {
                g.tick(16); g.push16(0x5020); g.pc = 0x2FDE; return;
            }
            0x5020 => {
                g.tick(12);
                g.pc = 0x5055;
                if g.should_yield() { return; }
                continue;
            }
            0x5022 => {
                g.tick(12); g.set_hl(0x5064);
                g.tick(16); g.push16(0x5028); g.pc = 0x3C36; return;
            }
            0x5028 => {
                g.tick(12);
                g.pc = 0x5055;
                if g.should_yield() { return; }
                continue;
            }
            0x502A => {
                g.tick(12); g.set_hl(0x5058);
                g.tick(16); g.push16(0x5030); g.pc = 0x3C36; return;
            }
            0x5030 => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x505D);
                g.tick(12); g.set_de(0x505D);
                g.tick(16); g.push16(0x5040); g.pc = 0x32F0; return;
            }
            0x5040 => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x5048); g.pc = 0x3306; return;
            }
            0x5048 => {
                g.tick(16); g.push16(0x504B); g.pc = 0x3273; return;
            }
            0x504B => {
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xD05B, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD65B, g.a);
                g.pc = 0x5055;
                if g.should_yield() { return; }
            }
            0x5055 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x507E => {
                g.tick(12); g.set_hl(0x4FB9);
                g.tick(16); g.push16(0x5084); g.pc = 0x3168; return;
            }
            0x5084 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5088 => {
                g.tick(12); g.set_hl(0x4FC5);
                g.tick(16); g.push16(0x508E); g.pc = 0x3168; return;
            }
            0x508E => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5092 => {
                g.tick(12); g.set_hl(0x4FD1);
                g.tick(16); g.push16(0x5098); g.pc = 0x3168; return;
            }
            0x5098 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x509C => {
                g.tick(12); g.set_hl(0x4FDD);
                g.tick(16); g.push16(0x50A2); g.pc = 0x3168; return;
            }
            0x50A2 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x50A6 => {
                g.tick(12); g.set_hl(0x4FE9);
                g.tick(16); g.push16(0x50AC); g.pc = 0x3168; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

