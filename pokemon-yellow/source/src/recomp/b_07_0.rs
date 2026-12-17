// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x07 (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_07_421e(g: &mut Gb) {
    loop {
        match g.pc {
            0x421E => {
                g.tick(16); g.push16(0x4221); g.pc = 0x16DD; return;
            }
            0x4221 => {
                g.tick(16); g.push16(0x4224); g.pc = 0x3E03; return;
            }
            0x4224 => {
                g.tick(16); g.push16(0x4227); g.pc = 0x3683; return;
            }
            0x4227 => {
                g.tick(16); g.push16(0x422A); g.pc = 0x36A3; return;
            }
            0x422A => {
                g.tick(12); g.set_hl(0x425F);
                g.tick(16); g.push16(0x4230); g.pc = 0x3C36; return;
            }
            0x4230 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.set_hl(0xC43A);
                g.tick(12); g.set_bc(0x080F);
                g.tick(8); g.a = 0x07;
                g.tick(12); g.write8(0xD12B, g.a);
                g.tick(8); g.a = 0x14;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x4248); g.pc = 0x3010; return;
            }
            0x4248 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x1D10;
                    return;
                }
                g.tick(12);
                g.pc = 0x4254;
                if g.should_yield() { return; }
                continue;
            }
            0x4254 => {
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x7E80);
                g.tick(16); g.push16(0x425C); g.pc = 0x3E84; return;
            }
            0x425C => {
                g.tick(16);
                g.pc = 0x1D10;
                return;
            }
            0x4264 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x42BD);
                g.tick(16); g.push16(0x4271); g.pc = 0x3C36; return;
            }
            0x4271 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD72F, g.a);
                g.tick(12); g.set_hl(0xCF7A);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xCF8A, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xCF8B, g.a);
                g.tick(12); g.a = g.read8(0xCC36);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.write8(0xCC36, g.a);
                g.tick(12); g.write8(0xCF92, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xCF93, g.a);
                g.tick(16); g.push16(0x4296); g.pc = 0x2AE0; return;
            }
            0x4296 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCC36, g.a);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x429C;
                if g.should_yield() { return; }
                continue;
            }
            0x429C => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCC5B);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0xD3AE);
                g.tick(16); g.push16(0x42B6); g.pc = 0x42B6; return;
            }
            0x42B6 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x42C2 => {
                g.tick(16); g.push16(0x42C5); g.pc = 0x3C29; return;
            }
            0x42C5 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD795);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD7A2);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x42DD);
                g.tick(12); g.a = g.read8(0xD638);
                g.tick(16);
                g.pc = 0x3D93;
                return;
            }
            0x42E1 => {
                g.tick(8); g.b = 0x2B;
                g.tick(16); g.push16(0x42E6); g.pc = 0x3422; return;
            }
            0x42E6 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x42E7;
                if g.should_yield() { return; }
                continue;
            }
            0x42E7 => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x42ED;
                if g.should_yield() { return; }
                continue;
            }
            0x42ED => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x12);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x42F3;
                if g.should_yield() { return; }
                continue;
            }
            0x42F3 => {
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x42FF); g.pc = 0x2817; return;
            }
            0x42FF => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(8); g.a = 0x80;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(16); g.push16(0x430F); g.pc = 0x3415; return;
            }
            0x430F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC109, g.a);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD638, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x431C => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4321;
                if g.should_yield() { return; }
                continue;
            }
            0x4321 => {
                g.tick(16); g.push16(0x4324); g.pc = 0x3DDB; return;
            }
            0x4324 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD638, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4358 => {
                g.tick(16); g.push16(0x435B); g.pc = 0x3C29; return;
            }
            0x435B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4363 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5AD2);
                g.tick(16); g.push16(0x436B); g.pc = 0x3E84; return;
            }
            0x436B => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x436F => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5B0F);
                g.tick(16); g.push16(0x4377); g.pc = 0x3E84; return;
            }
            0x4377 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x437B => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5B1B);
                g.tick(16); g.push16(0x4383); g.pc = 0x3E84; return;
            }
            0x4383 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4392 => {
                g.tick(12); g.a = g.read8(0xD74A);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x439A); g.pc = 0x4904; return;
                }
                g.tick(12);
                g.pc = 0x439A;
                if g.should_yield() { return; }
                continue;
            }
            0x439A => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF0C, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_hl(0x43AD);
                g.tick(12); g.a = g.read8(0xD5EF);
                g.tick(16); g.push16(0x43AC); g.pc = 0x3D93; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_07_43ac(g: &mut Gb) {
    loop {
        match g.pc {
            0x43AC => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x43DB => {
                g.tick(12); g.a = g.read8(0xD74A);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x43E1;
                if g.should_yield() { return; }
                continue;
            }
            0x43E1 => {
                g.tick(12); g.a = g.read8(0xCF10);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x43E6;
                if g.should_yield() { return; }
                continue;
            }
            0x43E6 => {
                g.tick(8); g.a = 0x30;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x43F0); g.pc = 0x3EB4; return;
            }
            0x43F0 => {
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xEF; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x43FB => {
                g.tick(8); g.a = 0x06;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(12); g.set_de(0x440B);
                g.tick(16); g.push16(0x4405); g.pc = 0x363D; return;
            }
            0x4405 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x440F => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4415;
                if g.should_yield() { return; }
                continue;
            }
            0x4415 => {
                g.tick(8); g.a = 0x30;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x441F); g.pc = 0x3EB4; return;
            }
            0x441F => {
                g.tick(8); g.a = 0x2D;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x4429); g.pc = 0x3EB4; return;
            }
            0x4429 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x442F => {
                g.tick(16); g.push16(0x4432); g.pc = 0x3DDB; return;
            }
            0x4432 => {
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(12); g.set_de(0x445C);
                g.tick(16); g.push16(0x443B); g.pc = 0x3509; return;
            }
            0x443B => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(16); g.push16(0x4442); g.pc = 0x3415; return;
            }
            0x4442 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x444C); g.pc = 0x3488; return;
            }
            0x444C => {
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x4456); g.pc = 0x3488; return;
            }
            0x4456 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x445F => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4464;
                if g.should_yield() { return; }
                continue;
            }
            0x4464 => {
                g.tick(12); g.set_hl(0xD746);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD74A);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x4479); g.pc = 0x3488; return;
            }
            0x4479 => {
                g.tick(12); g.set_hl(0xD732);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x4481); g.pc = 0x216B; return;
            }
            0x4481 => {
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4487 => {
                g.tick(12); g.set_hl(0xD74A);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xFC;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x0D;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4498); g.pc = 0x2817; return;
            }
            0x4498 => {
                g.tick(16); g.push16(0x449B); g.pc = 0x3DDB; return;
            }
            0x449B => {
                g.tick(8); g.a = 0x0E;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x44A2); g.pc = 0x2817; return;
            }
            0x44A2 => {
                g.tick(16); g.push16(0x44A5); g.pc = 0x3DDB; return;
            }
            0x44A5 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xC111, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xC119, g.a);
                g.tick(8); g.a = 0x0F;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x44B6); g.pc = 0x2817; return;
            }
            0x44B6 => {
                g.tick(16); g.push16(0x44B9); g.pc = 0x3DDB; return;
            }
            0x44B9 => {
                g.tick(8); g.a = 0x10;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x44C0); g.pc = 0x2817; return;
            }
            0x44C0 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x44CA => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_cp(0x06);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x44D0;
                if g.should_yield() { return; }
                continue;
            }
            0x44D0 => {
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x44DA); g.pc = 0x3488; return;
            }
            0x44DA => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x44E4); g.pc = 0x3488; return;
            }
            0x44E4 => {
                g.tick(16); g.push16(0x44E7); g.pc = 0x231C; return;
            }
            0x44E7 => {
                g.tick(8); g.a = 0x0A;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x44EE); g.pc = 0x2817; return;
            }
            0x44EE => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(8); g.a = 0x40;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(16); g.push16(0x44FB); g.pc = 0x3415; return;
            }
            0x44FB => {
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x07;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_07_4506(g: &mut Gb) {
    loop {
        match g.pc {
            0x4506 => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x450B;
                if g.should_yield() { return; }
                continue;
            }
            0x450B => {
                g.tick(16); g.push16(0x450E); g.pc = 0x3DDB; return;
            }
            0x450E => {
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4514 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(12); g.set_de(0x4524);
                g.tick(16); g.push16(0x451E); g.pc = 0x363D; return;
            }
            0x451E => {
                g.tick(8); g.a = 0x09;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4529 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4564;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4530;
                if g.should_yield() { return; }
                continue;
            }
            0x4530 => {
                g.tick(8); g.a = 0x2C;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x453A); g.pc = 0x3EB4; return;
            }
            0x453A => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x4545); g.pc = 0x3488; return;
            }
            0x4545 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD714, g.a);
                g.tick(8); g.a = 0x66;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x4552); g.pc = 0x2E93; return;
            }
            0x4552 => {
                g.tick(8); g.a = 0xFC;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x455E); g.pc = 0x2817; return;
            }
            0x455E => {
                g.tick(8); g.a = 0x0A;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4564 => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x456A;
                if g.should_yield() { return; }
                continue;
            }
            0x456A => {
                g.tick(12); g.a = g.read8(0xCF0F);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4570;
                if g.should_yield() { return; }
                continue;
            }
            0x4570 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(8); g.a = 0x10;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(12); g.write8(0xCCD4, g.a);
                g.tick(16); g.push16(0x4585); g.pc = 0x3415; return;
            }
            0x4585 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4586 => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4599;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x458D;
                if g.should_yield() { return; }
                continue;
            }
            0x458D => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(8); g.a = 0x20;
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(12);
                g.pc = 0x45A6;
                if g.should_yield() { return; }
                continue;
            }
            0x4599 => {
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(12); g.set_de(0x45AF);
                g.tick(16); g.push16(0x45A2); g.pc = 0x3509; return;
            }
            0x45A2 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD38, g.a);
                g.pc = 0x45A6;
                if g.should_yield() { return; }
            }
            0x45A6 => {
                g.tick(16); g.push16(0x45A9); g.pc = 0x3415; return;
            }
            0x45A9 => {
                g.tick(8); g.a = 0x0B;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x45B8 => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x45BD;
                if g.should_yield() { return; }
                continue;
            }
            0x45BD => {
                g.tick(8); g.a = 0x12;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x45C4); g.pc = 0x2817; return;
            }
            0x45C4 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x0C;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x45CE => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_cp(0x06);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x45D4;
                if g.should_yield() { return; }
                continue;
            }
            0x45D4 => {
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x45E3); g.pc = 0x3488; return;
            }
            0x45E3 => {
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0xDE;
                g.tick(16); g.push16(0x45EA); g.pc = 0x2211; return;
            }
            0x45EA => {
                g.tick(8); g.a = 0x0B;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x45F1); g.pc = 0x2817; return;
            }
            0x45F1 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF9B, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF95, g.a);
                g.tick(8); g.a = 0x22;
                g.tick(16); g.push16(0x4600); g.pc = 0x3EB4; return;
            }
            0x4600 => {
                g.tick(8); g.a = g.read8(0xFF95);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF95, g.a);
                g.tick(8); g.a = 0x20;
                g.tick(16); g.push16(0x460A); g.pc = 0x3EB4; return;
            }
            0x460A => {
                g.tick(12); g.set_de(0xCC97);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4614); g.pc = 0x363D; return;
            }
            0x4614 => {
                g.tick(8); g.a = 0x0D;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x461A => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4620;
                if g.should_yield() { return; }
                continue;
            }
            0x4620 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x4628); g.pc = 0x328B; return;
            }
            0x4628 => {
                g.tick(8); g.a = 0xE1;
                g.tick(12); g.write8(0xD058, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD05C, g.a);
                g.tick(12); g.set_hl(0x4BAE);
                g.tick(12); g.set_de(0x4BB3);
                g.tick(16); g.push16(0x463B); g.pc = 0x32F0; return;
            }
            0x463B => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x0E;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_07_4651(g: &mut Gb) {
    loop {
        match g.pc {
            0x4651 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.a = g.read8(0xCF0B);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.b = 0x03;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4660;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x465E;
                if g.should_yield() { return; }
                continue;
            }
            0x465E => {
                g.tick(8); g.b = 0x02;
                g.pc = 0x4660;
                if g.should_yield() { return; }
            }
            0x4660 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xD714, g.a);
                g.tick(8); g.a = 0xFC;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(16); g.push16(0x4671); g.pc = 0x231C; return;
            }
            0x4671 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x4679); g.pc = 0x3295; return;
            }
            0x4679 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xC111, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC119, g.a);
                g.tick(8); g.a = 0x07;
                g.tick(16); g.push16(0x4687); g.pc = 0x3EB4; return;
            }
            0x4687 => {
                g.tick(12); g.set_hl(0xD74A);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x0F;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4692 => {
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x4697); g.pc = 0x372F; return;
            }
            0x4697 => {
                g.tick(8); g.a = 0x0C;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x469E); g.pc = 0x2817; return;
            }
            0x469E => {
                g.tick(8); g.b = 0x02;
                g.tick(12); g.set_hl(0x59BD);
                g.tick(16); g.push16(0x46A6); g.pc = 0x3E84; return;
            }
            0x46A6 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(12); g.set_de(0x46C6);
                g.tick(16); g.push16(0x46B0); g.pc = 0x363D; return;
            }
            0x46B0 => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x46BB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x46B7;
                if g.should_yield() { return; }
                continue;
            }
            0x46B7 => {
                g.tick(8); g.a = 0xC0;
                g.tick(12);
                g.pc = 0x46BD;
                if g.should_yield() { return; }
                continue;
            }
            0x46BB => {
                g.tick(8); g.a = 0x80;
                g.pc = 0x46BD;
                if g.should_yield() { return; }
            }
            0x46BD => {
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(8); g.a = 0x10;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x46CE => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x46ED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x46D5;
                if g.should_yield() { return; }
                continue;
            }
            0x46D5 => {
                g.tick(8); g.a = 0xFC;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x2B;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x46E4); g.pc = 0x3EB4; return;
            }
            0x46E4 => {
                g.tick(16); g.push16(0x46E7); g.pc = 0x216B; return;
            }
            0x46E7 => {
                g.tick(8); g.a = 0x11;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x46ED => {
                g.tick(12); g.a = g.read8(0xCF0F);
                g.tick(8); g.alu_cp(0x05);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4703;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x46F4;
                if g.should_yield() { return; }
                continue;
            }
            0x46F4 => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x46FF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x46FB;
                if g.should_yield() { return; }
                continue;
            }
            0x46FB => {
                g.tick(8); g.a = 0x0C;
                g.tick(12);
                g.pc = 0x4707;
                if g.should_yield() { return; }
                continue;
            }
            0x46FF => {
                g.tick(8); g.a = 0x08;
                g.tick(12);
                g.pc = 0x4707;
                if g.should_yield() { return; }
                continue;
            }
            0x4703 => {
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4706;
                if g.should_yield() { return; }
                continue;
            }
            0x4706 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x4707;
                if g.should_yield() { return; }
            }
            0x4707 => {
                g.tick(12); g.write8(0xC109, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x470B => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xC109, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD430, g.a);
                g.tick(8); g.b = 0x3F;
                g.tick(12); g.set_hl(0x44FA);
                g.tick(16); g.push16(0x471D); g.pc = 0x3E84; return;
            }
            0x471D => {
                g.tick(16); g.push16(0x4720); g.pc = 0x1525; return;
            }
            0x4720 => {
                g.tick(8); g.a = 0x1A;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4727); g.pc = 0x2817; return;
            }
            0x4727 => {
                g.tick(8); g.a = 0x12;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x472D => {
                g.tick(8); g.a = 0x1B;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4734); g.pc = 0x2817; return;
            }
            0x4734 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x16;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x473E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(16); g.push16(0x4744); g.pc = 0x3C29; return;
            }
            0x4744 => {
                g.tick(16); g.push16(0x4747); g.pc = 0x2233; return;
            }
            0x4747 => {
                g.tick(8); g.b = 0x02;
                g.tick(12); g.set_hl(0x59BD);
                g.tick(16); g.push16(0x474F); g.pc = 0x3E84; return;
            }
            0x474F => {
                g.tick(8); g.a = 0x13;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4756); g.pc = 0x2817; return;
            }
            0x4756 => {
                g.tick(12); g.set_hl(0x5BE0);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x475E); g.pc = 0x3E84; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_07_475e(g: &mut Gb) {
    loop {
        match g.pc {
            0x475E => {
                g.tick(16); g.push16(0x4761); g.pc = 0x48B9; return;
            }
            0x4761 => {
                g.tick(8); g.a = 0x2B;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x476B); g.pc = 0x3EB4; return;
            }
            0x476B => {
                g.tick(12); g.a = g.read8(0xCD37);
                g.tick(12); g.write8(0xD156, g.a);
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0xCC97);
                g.tick(8); g.a = 0x40;
                g.tick(16); g.push16(0x477C); g.pc = 0x166E; return;
            }
            0x477C => {
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(12); g.set_de(0xCC97);
                g.tick(16); g.push16(0x4788); g.pc = 0x363D; return;
            }
            0x4788 => {
                g.tick(8); g.a = 0x14;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x478E => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x4799); g.pc = 0x3488; return;
            }
            0x4799 => {
                g.tick(8); g.a = 0x06;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x47A3); g.pc = 0x3488; return;
            }
            0x47A3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x47A4 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x47AA;
                if g.should_yield() { return; }
                continue;
            }
            0x47AA => {
                g.tick(16); g.push16(0x47AD); g.pc = 0x3C29; return;
            }
            0x47AD => {
                g.tick(16); g.push16(0x47B0); g.pc = 0x216B; return;
            }
            0x47B0 => {
                g.tick(8); g.a = 0xFC;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(16); g.push16(0x47B8); g.pc = 0x478E; return;
            }
            0x47B8 => {
                g.tick(8); g.a = 0x14;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x47BF); g.pc = 0x2817; return;
            }
            0x47BF => {
                g.tick(16); g.push16(0x47C2); g.pc = 0x1E64; return;
            }
            0x47C2 => {
                g.tick(16); g.push16(0x47C5); g.pc = 0x478E; return;
            }
            0x47C5 => {
                g.tick(8); g.a = 0x15;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x47CC); g.pc = 0x2817; return;
            }
            0x47CC => {
                g.tick(16); g.push16(0x47CF); g.pc = 0x1E64; return;
            }
            0x47CF => {
                g.tick(16); g.push16(0x47D2); g.pc = 0x478E; return;
            }
            0x47D2 => {
                g.tick(8); g.a = 0x16;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x47D9); g.pc = 0x2817; return;
            }
            0x47D9 => {
                g.tick(16); g.push16(0x47DC); g.pc = 0x1E64; return;
            }
            0x47DC => {
                g.tick(8); g.a = 0x17;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x47E3); g.pc = 0x2817; return;
            }
            0x47E3 => {
                g.tick(16); g.push16(0x47E6); g.pc = 0x3DDB; return;
            }
            0x47E6 => {
                g.tick(8); g.a = 0x2E;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x47F0); g.pc = 0x3EB4; return;
            }
            0x47F0 => {
                g.tick(8); g.a = 0x2F;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x47FA); g.pc = 0x3EB4; return;
            }
            0x47FA => {
                g.tick(16); g.push16(0x47FD); g.pc = 0x478E; return;
            }
            0x47FD => {
                g.tick(8); g.a = 0x18;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4804); g.pc = 0x2817; return;
            }
            0x4804 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.a = 0x0C;
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x480F); g.pc = 0x3488; return;
            }
            0x480F => {
                g.tick(16); g.push16(0x4812); g.pc = 0x3DDB; return;
            }
            0x4812 => {
                g.tick(8); g.a = 0x19;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4819); g.pc = 0x2817; return;
            }
            0x4819 => {
                g.tick(12); g.set_hl(0xD74A);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD5F3, g.a);
                g.tick(12); g.set_hl(0xD74D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x4832); g.pc = 0x3EB4; return;
            }
            0x4832 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x483C); g.pc = 0x3EB4; return;
            }
            0x483C => {
                g.tick(12); g.a = g.read8(0xD156);
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0xCC97);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x4849); g.pc = 0x166E; return;
            }
            0x4849 => {
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(16); g.push16(0x484E); g.pc = 0x2233; return;
            }
            0x484E => {
                g.tick(8); g.b = 0x02;
                g.tick(12); g.set_hl(0x59BD);
                g.tick(16); g.push16(0x4856); g.pc = 0x3E84; return;
            }
            0x4856 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(12); g.set_de(0xCC97);
                g.tick(16); g.push16(0x4860); g.pc = 0x363D; return;
            }
            0x4860 => {
                g.tick(8); g.a = 0x15;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_07_4866(g: &mut Gb) {
    loop {
        match g.pc {
            0x4866 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x486C;
                if g.should_yield() { return; }
                continue;
            }
            0x486C => {
                g.tick(16); g.push16(0x486F); g.pc = 0x216B; return;
            }
            0x486F => {
                g.tick(8); g.a = 0x2B;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x4879); g.pc = 0x3EB4; return;
            }
            0x4879 => {
                g.tick(12); g.set_hl(0xD7EA);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x23;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x488C); g.pc = 0x3EB4; return;
            }
            0x488C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x16;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4896 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4897 => {
                g.tick(12); g.set_hl(0xD31D);
                g.tick(12); g.set_bc(0x0000);
                g.pc = 0x489D;
                if g.should_yield() { return; }
            }
            0x489D => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x48A1;
                if g.should_yield() { return; }
                continue;
            }
            0x48A1 => {
                g.tick(8); g.alu_cp(0x46);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x48A9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x48A5;
                if g.should_yield() { return; }
                continue;
            }
            0x48A5 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(12);
                g.pc = 0x489D;
                if g.should_yield() { return; }
                continue;
            }
            0x48A9 => {
                g.tick(12); g.set_hl(0xD31C);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF95, g.a);
                g.tick(16); g.push16(0x48B8); g.pc = 0x2ABD; return;
            }
            0x48B8 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x48B9 => {
                g.tick(8); g.a = 0x7C;
                g.tick(8); g.write8(0xFFEB, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(8); g.write8(0xFFEE, g.a);
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x48D3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x48C8;
                if g.should_yield() { return; }
                continue;
            }
            0x48C8 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xCD37, g.a);
                g.tick(8); g.a = 0x30;
                g.tick(8); g.b = 0x0B;
                g.tick(12);
                g.pc = 0x48F6;
                if g.should_yield() { return; }
                continue;
            }
            0x48D3 => {
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x48E2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x48D7;
                if g.should_yield() { return; }
                continue;
            }
            0x48D7 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCD37, g.a);
                g.tick(8); g.a = 0x30;
                g.tick(8); g.b = 0x09;
                g.tick(12);
                g.pc = 0x48F6;
                if g.should_yield() { return; }
                continue;
            }
            0x48E2 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCD37, g.a);
                g.tick(8); g.b = 0x0A;
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x48F4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x48F0;
                if g.should_yield() { return; }
                continue;
            }
            0x48F0 => {
                g.tick(8); g.a = 0x40;
                g.tick(12);
                g.pc = 0x48F6;
                if g.should_yield() { return; }
                continue;
            }
            0x48F4 => {
                g.tick(8); g.a = 0x20;
                g.pc = 0x48F6;
                if g.should_yield() { return; }
            }
            0x48F6 => {
                g.tick(8); g.write8(0xFFEC, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.write8(0xFFED, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x4903); g.pc = 0x3295; return;
            }
            0x4903 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4904 => {
                g.tick(12); g.set_hl(0x4946);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD36B, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD36C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4959 => {
                g.tick(12); g.a = g.read8(0xD74A);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4968;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4960;
                if g.should_yield() { return; }
                continue;
            }
            0x4960 => {
                g.tick(12); g.set_hl(0x497D);
                g.tick(16); g.push16(0x4966); g.pc = 0x3C36; return;
            }
            0x4966 => {
                g.tick(12);
                g.pc = 0x497A;
                if g.should_yield() { return; }
                continue;
            }
            0x4968 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4974;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x496C;
                if g.should_yield() { return; }
                continue;
            }
            0x496C => {
                g.tick(12); g.set_hl(0x4982);
                g.tick(16); g.push16(0x4972); g.pc = 0x3C36; return;
            }
            0x4972 => {
                g.tick(12);
                g.pc = 0x497A;
                if g.should_yield() { return; }
                continue;
            }
            0x4974 => {
                g.tick(12); g.set_hl(0x4987);
                g.tick(16); g.push16(0x497A); g.pc = 0x3C36; return;
            }
            0x497A => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x498D => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.a = g.read8(0xD74A);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x49AC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4999;
                if g.should_yield() { return; }
                continue;
            }
            0x4999 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_hl(0x49A7);
                g.tick(16); g.push16(0x49A4); g.pc = 0x3C36; return;
            }
            0x49A4 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x49AC => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD4F, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD50, g.a);
                g.tick(8); g.a = 0x4C;
                g.tick(16); g.push16(0x49BA); g.pc = 0x3EB4; return;
            }
            0x49BA => {
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x49C3 => {
                g.tick(12); g.a = g.read8(0xD746);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x49D9;
                    return;
                }
                g.tick(8);
                g.pc = 0x49CA;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_07_49ca(g: &mut Gb) {
    loop {
        match g.pc {
            0x49CA => {
                g.tick(12); g.set_hl(0xD2F6);
                g.tick(8); g.b = 0x13;
                g.tick(16); g.push16(0x49D2); g.pc = 0x2A81; return;
            }
            0x49D2 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x49EC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x49D9;
                if g.should_yield() { return; }
                continue;
            }
            0x49D9 => {
                g.tick(12); g.set_hl(0x4A9F);
                g.tick(16); g.push16(0x49DF); g.pc = 0x3C36; return;
            }
            0x49DF => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(8); g.a = 0x56;
                g.tick(16); g.push16(0x49E9); g.pc = 0x3EB4; return;
            }
            0x49E9 => {
                g.tick(16);
                g.pc = 0x4A6F;
                if g.should_yield() { return; }
                continue;
            }
            0x49EC => {
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x49F1); g.pc = 0x3422; return;
            }
            0x49F1 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A69;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x49F3;
                if g.should_yield() { return; }
                continue;
            }
            0x49F3 => {
                g.tick(12); g.set_hl(0xD2F6);
                g.tick(8); g.b = 0x13;
                g.tick(16); g.push16(0x49FB); g.pc = 0x2A81; return;
            }
            0x49FB => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.alu_cp(0x02);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4A69;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A02;
                if g.should_yield() { return; }
                continue;
            }
            0x4A02 => {
                g.tick(12); g.a = g.read8(0xD7EA);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A52;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A09;
                if g.should_yield() { return; }
                continue;
            }
            0x4A09 => {
                g.tick(12); g.a = g.read8(0xD74A);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A4A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A10;
                if g.should_yield() { return; }
                continue;
            }
            0x4A10 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A2B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A14;
                if g.should_yield() { return; }
                continue;
            }
            0x4A14 => {
                g.tick(12); g.a = g.read8(0xD72D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A23;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A1B;
                if g.should_yield() { return; }
                continue;
            }
            0x4A1B => {
                g.tick(12); g.set_hl(0x4A72);
                g.tick(16); g.push16(0x4A21); g.pc = 0x3C36; return;
            }
            0x4A21 => {
                g.tick(12);
                g.pc = 0x4A6F;
                if g.should_yield() { return; }
                continue;
            }
            0x4A23 => {
                g.tick(12); g.set_hl(0x4A77);
                g.tick(16); g.push16(0x4A29); g.pc = 0x3C36; return;
            }
            0x4A29 => {
                g.tick(12);
                g.pc = 0x4A6F;
                if g.should_yield() { return; }
                continue;
            }
            0x4A2B => {
                g.tick(8); g.b = 0x46;
                g.tick(16); g.push16(0x4A30); g.pc = 0x3422; return;
            }
            0x4A30 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A3A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A32;
                if g.should_yield() { return; }
                continue;
            }
            0x4A32 => {
                g.tick(12); g.set_hl(0x4A7C);
                g.tick(16); g.push16(0x4A38); g.pc = 0x3C36; return;
            }
            0x4A38 => {
                g.tick(12);
                g.pc = 0x4A6F;
                if g.should_yield() { return; }
                continue;
            }
            0x4A3A => {
                g.tick(12); g.set_hl(0x4A81);
                g.tick(16); g.push16(0x4A40); g.pc = 0x3C36; return;
            }
            0x4A40 => {
                g.tick(16); g.push16(0x4A43); g.pc = 0x4897; return;
            }
            0x4A43 => {
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xD5EF, g.a);
                g.tick(12);
                g.pc = 0x4A6F;
                if g.should_yield() { return; }
                continue;
            }
            0x4A4A => {
                g.tick(12); g.set_hl(0x4A8B);
                g.tick(16); g.push16(0x4A50); g.pc = 0x3C36; return;
            }
            0x4A50 => {
                g.tick(12);
                g.pc = 0x4A6F;
                if g.should_yield() { return; }
                continue;
            }
            0x4A52 => {
                g.tick(12); g.set_hl(0xD74A);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(4, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x10; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A69;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A5B;
                if g.should_yield() { return; }
                continue;
            }
            0x4A5B => {
                g.tick(12); g.set_bc(0x0405);
                g.tick(16); g.push16(0x4A61); g.pc = 0x3E3F; return;
            }
            0x4A61 => {
                g.tick(12); g.set_hl(0x4A90);
                g.tick(16); g.push16(0x4A67); g.pc = 0x3C36; return;
            }
            0x4A67 => {
                g.tick(12);
                g.pc = 0x4A6F;
                if g.should_yield() { return; }
                continue;
            }
            0x4A69 => {
                g.tick(12); g.set_hl(0x4A9A);
                g.tick(16); g.push16(0x4A6F); g.pc = 0x3C36; return;
            }
            0x4A6F => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4AA5 => {
                g.tick(12); g.set_hl(0x4AAE);
                g.tick(16); g.push16(0x4AAB); g.pc = 0x3C36; return;
            }
            0x4AAB => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4AB9 => {
                g.tick(12); g.set_hl(0x4AC2);
                g.tick(16); g.push16(0x4ABF); g.pc = 0x3C36; return;
            }
            0x4ABF => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_07_4ac8(g: &mut Gb) {
    loop {
        match g.pc {
            0x4AC8 => {
                g.tick(12); g.set_hl(0x4AD1);
                g.tick(16); g.push16(0x4ACE); g.pc = 0x3C36; return;
            }
            0x4ACE => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4AD7 => {
                g.tick(12); g.set_hl(0x4AE0);
                g.tick(16); g.push16(0x4ADD); g.pc = 0x3C36; return;
            }
            0x4ADD => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4AE6 => {
                g.tick(12); g.set_hl(0x4AEF);
                g.tick(16); g.push16(0x4AEC); g.pc = 0x3C36; return;
            }
            0x4AEC => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4AF5 => {
                g.tick(12); g.set_hl(0x4AFE);
                g.tick(16); g.push16(0x4AFB); g.pc = 0x3C36; return;
            }
            0x4AFB => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4B04 => {
                g.tick(12); g.set_hl(0x4B25);
                g.tick(16); g.push16(0x4B0A); g.pc = 0x3C36; return;
            }
            0x4B0A => {
                g.tick(12); g.set_hl(0x4B2A);
                g.tick(16); g.push16(0x4B10); g.pc = 0x3C36; return;
            }
            0x4B10 => {
                g.tick(12); g.set_hl(0x4B30);
                g.tick(16); g.push16(0x4B16); g.pc = 0x3C36; return;
            }
            0x4B16 => {
                g.tick(12); g.set_hl(0x4B35);
                g.tick(16); g.push16(0x4B1C); g.pc = 0x3C36; return;
            }
            0x4B1C => {
                g.tick(12); g.set_hl(0x4B3A);
                g.tick(16); g.push16(0x4B22); g.pc = 0x3C36; return;
            }
            0x4B22 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4B40 => {
                g.tick(8); g.a = 0x54;
                g.tick(12); g.write8(0xD716, g.a);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x4B4B); g.pc = 0x2E93; return;
            }
            0x4B4B => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_hl(0x4B85);
                g.tick(16); g.push16(0x4B56); g.pc = 0x3C36; return;
            }
            0x4B56 => {
                g.tick(12); g.set_hl(0x4B8A);
                g.tick(16); g.push16(0x4B5C); g.pc = 0x3C36; return;
            }
            0x4B5C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(8); g.a = 0x54;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(16); g.push16(0x4B70); g.pc = 0x391C; return;
            }
            0x4B70 => {
                g.tick(8); g.a = 0xA3;
                g.tick(12); g.write8(0xD171, g.a);
                g.tick(16); g.push16(0x4B78); g.pc = 0x152D; return;
            }
            0x4B78 => {
                g.tick(12); g.set_hl(0xD74A);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4B91 => {
                g.tick(12); g.set_hl(0x4B9A);
                g.tick(16); g.push16(0x4B97); g.pc = 0x3C36; return;
            }
            0x4B97 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4BA0 => {
                g.tick(12); g.set_hl(0x4BA9);
                g.tick(16); g.push16(0x4BA6); g.pc = 0x3C36; return;
            }
            0x4BA6 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4BB9 => {
                g.tick(12); g.set_hl(0x4BC2);
                g.tick(16); g.push16(0x4BBF); g.pc = 0x3C36; return;
            }
            0x4BBF => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4BC8 => {
                g.tick(8); g.e = 0x01;
                g.tick(12); g.set_hl(0x4000);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x4BD2); g.pc = 0x3E84; return;
            }
            0x4BD2 => {
                g.tick(12); g.set_hl(0x4BDB);
                g.tick(16); g.push16(0x4BD8); g.pc = 0x3C36; return;
            }
            0x4BD8 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4BE1 => {
                g.tick(12); g.set_hl(0x4BEA);
                g.tick(16); g.push16(0x4BE7); g.pc = 0x3C36; return;
            }
            0x4BE7 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4C14 => {
                g.tick(12); g.set_hl(0x4C1D);
                g.tick(16); g.push16(0x4C1A); g.pc = 0x3C36; return;
            }
            0x4C1A => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4C7A => {
                g.tick(16); g.push16(0x4C7D); g.pc = 0x4C8A; return;
            }
            0x4C7D => {
                g.tick(16); g.push16(0x4C80); g.pc = 0x3C29; return;
            }
            0x4C80 => {
                g.tick(12); g.set_hl(0x4CA2);
                g.tick(12); g.a = g.read8(0xD60C);
                g.tick(16); g.push16(0x4C89); g.pc = 0x3D93; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

