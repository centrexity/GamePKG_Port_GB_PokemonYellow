// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x1C (part 2).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_1c_517b(g: &mut Gb) {
    loop {
        match g.pc {
            0x517B => {
                g.tick(16); g.push16(0x517E); g.pc = 0x3DDB; return;
            }
            0x517E => {
                g.tick(16); g.push16(0x5181); g.pc = 0x3DE0; return;
            }
            0x5181 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD08A, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD09A, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5233 => {
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4);
                g.pc = 0x5235;
                if g.should_yield() { return; }
            }
            0x5235 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD09A, g.a);
                g.tick(16); g.push16(0x523C); g.pc = 0x3DF2; return;
            }
            0x523C => {
                g.tick(16); g.push16(0x523F); g.pc = 0x16DD; return;
            }
            0x523F => {
                g.tick(16); g.push16(0x5242); g.pc = 0x0082; return;
            }
            0x5242 => {
                g.tick(16); g.push16(0x5245); g.pc = 0x07D7; return;
            }
            0x5245 => {
                g.tick(16); g.push16(0x5248); g.pc = 0x3683; return;
            }
            0x5248 => {
                g.tick(16); g.push16(0x524B); g.pc = 0x231C; return;
            }
            0x524B => {
                g.tick(16);
                g.pc = 0x3E03;
                return;
            }
            0x524E => {
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCD5B, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.set_de(0xCEE9);
                g.tick(16); g.push16(0x525A); g.pc = 0x537A; return;
            }
            0x525A => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x525F); g.pc = 0x52E1; return;
            }
            0x525F => {
                g.tick(16); g.push16(0x5262); g.pc = 0x52F6; return;
            }
            0x5262 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0xCD6D);
                g.pc = 0x5266;
                if g.should_yield() { return; }
            }
            0x5266 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.alu_cp(0x50);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5266;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x526D;
                if g.should_yield() { return; }
                continue;
            }
            0x526D => {
                g.tick(12); g.set_hl(0xC300);
                g.tick(12); g.set_de(0xC508);
                g.tick(12); g.set_bc(0x00A0);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x5279 => {
                g.tick(8); g.b = 0x03;
                g.tick(12); g.set_hl(0x6848);
                g.tick(16); g.push16(0x5281); g.pc = 0x3E84; return;
            }
            0x5281 => {
                g.tick(16); g.push16(0x5284); g.pc = 0x5362; return;
            }
            0x5284 => {
                g.tick(12); g.set_hl(0xC300);
                g.tick(12); g.set_de(0xCEE9);
                g.pc = 0x528A;
                if g.should_yield() { return; }
            }
            0x528A => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52A7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x528F;
                if g.should_yield() { return; }
                continue;
            }
            0x528F => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52A4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5292;
                if g.should_yield() { return; }
                continue;
            }
            0x5292 => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x5296); g.pc = 0x537A; return;
            }
            0x5296 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x19);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52A4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x529C;
                if g.should_yield() { return; }
                continue;
            }
            0x529C => {
                g.tick(16); g.push16(0x529F); g.pc = 0x52E1; return;
            }
            0x529F => {
                g.tick(8); g.a = 0x04;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.pc = 0x52A4;
                if g.should_yield() { return; }
            }
            0x52A4 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12);
                g.pc = 0x528A;
                if g.should_yield() { return; }
                continue;
            }
            0x52A7 => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52BF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52AB;
                if g.should_yield() { return; }
                continue;
            }
            0x52AB => {
                g.tick(12); g.set_hl(0xC42D);
                g.tick(12); g.set_bc(0x020F);
                g.tick(16); g.push16(0x52B4); g.pc = 0x16F0; return;
            }
            0x52B4 => {
                g.tick(12); g.set_hl(0xC456);
                g.tick(12); g.set_de(0x52D3);
                g.tick(16); g.push16(0x52BD); g.pc = 0x1723; return;
            }
            0x52BD => {
                g.tick(12);
                g.pc = 0x52C7;
                if g.should_yield() { return; }
                continue;
            }
            0x52BF => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.b = 0x00;
                g.tick(16); g.push16(0x52C7); g.pc = 0x524E; return;
            }
            0x52C7 => {
                g.tick(12); g.set_hl(0xC300);
                g.tick(12); g.set_de(0xC508);
                g.tick(12); g.set_bc(0x00A0);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x52E1 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.alu_and(0xF0);
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8); g.alu_add(0x18);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.alu_and(0x0F);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8); g.alu_add(0x18);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x52F6 => {
                g.tick(12); g.a = g.read8(0xCD5B);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0xC390);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5302;
                    return;
                }
                g.tick(8);
                g.pc = 0x52FF;
                if g.should_yield() { return; }
                continue;
            }
            0x52FF => {
                g.tick(12); g.set_hl(0xC380);
                g.pc = 0x5302;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_5302(g: &mut Gb) {
    loop {
        match g.pc {
            0x5302 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xFCFC);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x530A;
                if g.should_yield() { return; }
            }
            0x530A => {
                g.tick(12); g.set_de(0x0202);
                g.pc = 0x530D;
                if g.should_yield() { return; }
            }
            0x530D => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.pc = 0x530F;
                if g.should_yield() { return; }
            }
            0x530F => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCD5B);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD5B, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.a = 0x08;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x530F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5325;
                if g.should_yield() { return; }
                continue;
            }
            0x5325 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.a = 0x08;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x530D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x532E;
                if g.should_yield() { return; }
                continue;
            }
            0x532E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x532F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD5C, g.a);
                g.tick(12); g.set_de(0x0202);
                g.pc = 0x5336;
                if g.should_yield() { return; }
            }
            0x5336 => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.pc = 0x5338;
                if g.should_yield() { return; }
            }
            0x5338 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCD5B);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCD5C);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_xor(0x20);
                g.tick(12); g.write8(0xCD5C, g.a);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.a = 0x08;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5338;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5351;
                if g.should_yield() { return; }
                continue;
            }
            0x5351 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCD5B);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.a = 0x08;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5336;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5361;
                if g.should_yield() { return; }
                continue;
            }
            0x5361 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5362 => {
                g.tick(12); g.set_de(0xCEE9);
                g.pc = 0x5365;
                if g.should_yield() { return; }
            }
            0x5365 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x536A;
                if g.should_yield() { return; }
                continue;
            }
            0x536A => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.pc = 0x536D;
                if g.should_yield() { return; }
            }
            0x536D => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5365;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5372;
                if g.should_yield() { return; }
                continue;
            }
            0x5372 => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5377;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5375;
                if g.should_yield() { return; }
                continue;
            }
            0x5375 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x5377;
                if g.should_yield() { return; }
            }
            0x5377 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x536D;
                if g.should_yield() { return; }
                continue;
            }
            0x537A => {
                g.tick(8); g.alu_cp(0x25);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x538D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x537E;
                if g.should_yield() { return; }
                continue;
            }
            0x537E => {
                g.tick(12); g.set_bc(0x0004);
                g.tick(12); g.set_hl(0x540B);
                g.pc = 0x5384;
                if g.should_yield() { return; }
            }
            0x5384 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x538A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5387;
                if g.should_yield() { return; }
                continue;
            }
            0x5387 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12);
                g.pc = 0x5384;
                if g.should_yield() { return; }
                continue;
            }
            0x538A => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x5396;
                if g.should_yield() { return; }
                continue;
            }
            0x538D => {
                g.tick(12); g.set_hl(0x539C);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.pc = 0x5396;
                if g.should_yield() { return; }
            }
            0x5396 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5753 => {
                g.tick(12); g.a = g.read8(0xD08A);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_cp(0x19);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x576E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x575B;
                if g.should_yield() { return; }
                continue;
            }
            0x575B => {
                g.tick(8); g.alu_cp(0x32);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x577E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x575F;
                if g.should_yield() { return; }
                continue;
            }
            0x575F => {
                g.tick(12); g.set_hl(0xC508);
                g.tick(12); g.set_de(0xC300);
                g.tick(12); g.set_bc(0x0090);
                g.tick(16); g.push16(0x576B); g.pc = 0x00B1; return;
            }
            0x576B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12);
                g.pc = 0x577E;
                if g.should_yield() { return; }
                continue;
            }
            0x576E => {
                g.tick(12); g.set_hl(0xC300);
                g.tick(8); g.b = 0x24;
                g.tick(12); g.set_de(0x0004);
                g.pc = 0x5776;
                if g.should_yield() { return; }
            }
            0x5776 => {
                g.tick(8); g.write8(g.hl(), 0xA0);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5776;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x577C;
                if g.should_yield() { return; }
                continue;
            }
            0x577C => {
                g.tick(8); g.a = 0x19;
                g.pc = 0x577E;
                if g.should_yield() { return; }
            }
            0x577E => {
                g.tick(12); g.write8(0xD08A, g.a);
                g.tick(16);
                g.pc = 0x1E64;
                return;
            }
            0x5784 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12);
                g.pc = 0x5797;
                if g.should_yield() { return; }
                continue;
            }
            0x578C => {
                g.tick(12); g.set_hl(0xCF1E);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.pc = 0x5797;
                if g.should_yield() { return; }
            }
            0x5797 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0x57F6);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xCF1A);
                g.tick(8); g.alu_xor(0x01);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD08A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57B9;
                    return;
                }
                g.tick(8);
                g.pc = 0x57AB;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_57ab(g: &mut Gb) {
    loop {
        match g.pc {
            0x57AB => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57CA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57AE;
                if g.should_yield() { return; }
                continue;
            }
            0x57AE => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57B3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57B2;
                if g.should_yield() { return; }
                continue;
            }
            0x57B2 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x57B3;
                if g.should_yield() { return; }
            }
            0x57B3 => {
                g.tick(12); g.write8(0xD08A, g.a);
                g.tick(16);
                g.pc = 0x1E64;
                return;
            }
            0x57B9 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xCC5B);
                g.tick(12); g.set_de(0xC300);
                g.tick(12); g.set_bc(0x0060);
                g.tick(16); g.push16(0x57C6); g.pc = 0x00B1; return;
            }
            0x57C6 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12);
                g.pc = 0x57AE;
                if g.should_yield() { return; }
                continue;
            }
            0x57CA => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xC302);
                g.tick(12); g.set_bc(0x0010);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(16); g.push16(0x57D7); g.pc = 0x3A74; return;
            }
            0x57D7 => {
                g.tick(8); g.c = 0x40;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57E2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57DE;
                if g.should_yield() { return; }
                continue;
            }
            0x57DE => {
                g.tick(8); g.alu_cp(0x08);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57E6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57E2;
                if g.should_yield() { return; }
                continue;
            }
            0x57E2 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.c = 0x01;
                g.pc = 0x57E6;
                if g.should_yield() { return; }
            }
            0x57E6 => {
                g.tick(8); g.b = 0x04;
                g.tick(12); g.set_de(0x0004);
                g.pc = 0x57EB;
                if g.should_yield() { return; }
            }
            0x57EB => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57EB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57F2;
                if g.should_yield() { return; }
                continue;
            }
            0x57F2 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12);
                g.pc = 0x57AE;
                if g.should_yield() { return; }
                continue;
            }
            0x57F9 => {
                g.tick(12); g.set_hl(0x584D);
                g.tick(8); g.a = 0x1E;
                g.pc = 0x57FE;
                if g.should_yield() { return; }
            }
            0x57FE => {
                g.tick(12); g.set_bc(0x0000);
                g.pc = 0x5801;
                if g.should_yield() { return; }
            }
            0x5801 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(16); g.push16(0x5813); g.pc = 0x15FE; return;
            }
            0x5813 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = 0x06;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5801;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x581D;
                if g.should_yield() { return; }
                continue;
            }
            0x581D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x581E => {
                g.tick(16); g.push16(0x5821); g.pc = 0x0061; return;
            }
            0x5821 => {
                g.tick(12); g.set_hl(0x584D);
                g.tick(8); g.a = 0x1E;
                g.tick(12); g.set_bc(0x0000);
                g.pc = 0x5829;
                if g.should_yield() { return; }
            }
            0x5829 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.c); g.c = v_r;
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x5840); g.pc = 0x009D; return;
            }
            0x5840 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = 0x06;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5829;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x584A;
                if g.should_yield() { return; }
                continue;
            }
            0x584A => {
                g.tick(16);
                g.pc = 0x007B;
                return;
            }
            0x5901 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x591F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x590A;
                if g.should_yield() { return; }
                continue;
            }
            0x590A => {
                g.tick(12); g.set_hl(0xD163);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(16); g.push16(0x5915); g.pc = 0x5996; return;
            }
            0x5915 => {
                g.tick(12); g.write8(0xCD5B, g.a);
                g.tick(16); g.push16(0x591B); g.pc = 0x5970; return;
            }
            0x591B => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x591F => {
                g.tick(12); g.set_hl(0xC300);
                g.tick(12); g.set_de(0xCC5B);
                g.tick(12); g.set_bc(0x0060);
                g.tick(16); g.push16(0x592B); g.pc = 0x00B1; return;
            }
            0x592B => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x592F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(12); g.a = g.read8(0xCD5D);
                g.tick(16); g.push16(0x5938); g.pc = 0x5996; return;
            }
            0x5938 => {
                g.tick(12); g.write8(0xCD5B, g.a);
                g.tick(12);
                g.pc = 0x5970;
                if g.should_yield() { return; }
                continue;
            }
            0x5970 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.c = 0x10;
                g.tick(8); g.h = 0xC3;
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.alu_add(0x10);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.alu_cp(0x08);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5987;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5982;
                if g.should_yield() { return; }
                continue;
            }
            0x5982 => {
                g.tick(16); g.push16(0x5985); g.pc = 0x532F; return;
            }
            0x5985 => {
                g.tick(12);
                g.pc = 0x598A;
                if g.should_yield() { return; }
                continue;
            }
            0x5987 => {
                g.tick(16); g.push16(0x598A); g.pc = 0x530A; return;
            }
            0x598A => {
                g.tick(12); g.set_hl(0xC300);
                g.tick(12); g.set_de(0xCC5B);
                g.tick(12); g.set_bc(0x0060);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_5996(g: &mut Gb) {
    loop {
        match g.pc {
            0x5996 => {
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.a = 0x3A;
                g.tick(16); g.push16(0x599E); g.pc = 0x3EB4; return;
            }
            0x599E => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0x59BA);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_t = g.c; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x59B3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x59B1;
                if g.should_yield() { return; }
                continue;
            }
            0x59B1 => {
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.pc = 0x59B3;
                if g.should_yield() { return; }
            }
            0x59B3 => {
                g.tick(8); g.alu_and(0xF0);
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B86 => {
                g.tick(16); g.push16(0x5B89); g.pc = 0x36EC; return;
            }
            0x5B89 => {
                g.tick(12); g.set_hl(0x5C1D);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(12); g.set_bc(0x000E);
                g.tick(16); g.push16(0x5B95); g.pc = 0x3A74; return;
            }
            0x5B95 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCD0F, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCD34, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_de(0xCD29);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x5BA8); g.pc = 0x00B1; return;
            }
            0x5BA8 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.h = 0x00;
                g.tick(12); g.set_de(0x5E38);
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCD10, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCD11, g.a);
                g.tick(12); g.a = g.read8(0xCD0F);
                g.tick(12); g.set_de(0xCD13);
                g.tick(16); g.push16(0x5BC2); g.pc = 0x5C0C; return;
            }
            0x5BC2 => {
                g.tick(12); g.a = g.read8(0xCD34);
                g.tick(12); g.set_de(0xCD1E);
                g.tick(16); g.push16(0x5BCB); g.pc = 0x5C0C; return;
            }
            0x5BCB => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xCD12, g.a);
                g.tick(8); g.b = 0x02;
                g.tick(16); g.push16(0x5BD5); g.pc = 0x5DED; return;
            }
            0x5BD5 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BFA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BD9;
                if g.should_yield() { return; }
                continue;
            }
            0x5BD9 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xCD12, g.a);
                g.tick(16); g.push16(0x5BE1); g.pc = 0x5BFA; return;
            }
            0x5BE1 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD12, g.a);
                g.tick(16); g.push16(0x5BE9); g.pc = 0x35EF; return;
            }
            0x5BE9 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BFA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BEF;
                if g.should_yield() { return; }
                continue;
            }
            0x5BEF => {
                g.tick(16); g.push16(0x5BF2); g.pc = 0x5CA9; return;
            }
            0x5BF2 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5BFA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BF4;
                if g.should_yield() { return; }
                continue;
            }
            0x5BF4 => {
                g.tick(12); g.set_hl(0x5E61);
                g.tick(16); g.push16(0x5BFA); g.pc = 0x3C36; return;
            }
            0x5BFA => {
                g.tick(12); g.set_hl(0xCD12);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x5C0C => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x5C13); g.pc = 0x2E93; return;
            }
            0x5C13 => {
                g.tick(12); g.set_hl(0xCD6D);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x5CA9 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16); g.push16(0x5CB4); g.pc = 0x11C8; return;
            }
            0x5CB4 => {
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x5CB8); g.pc = 0x5D36; return;
            }
            0x5CB8 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.a = 0x01;
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5D31;
                    return;
                }
                g.tick(12);
                g.pc = 0x5CBE;
                if g.should_yield() { return; }
                continue;
            }
            0x5CBE => {
                g.tick(12); g.a = g.read8(0xCD0F);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                g.tick(8); g.a = 0x02;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D31;
                    return;
                }
                g.tick(8);
                g.pc = 0x5CCA;
                if g.should_yield() { return; }
                continue;
            }
            0x5CCA => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD18B);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x5CD6); g.pc = 0x3A74; return;
            }
            0x5CD6 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x5CDF); g.pc = 0x5DED; return;
            }
            0x5CDF => {
                g.tick(12); g.set_hl(0x5E5C);
                g.tick(16); g.push16(0x5CE5); g.pc = 0x3C36; return;
            }
            0x5CE5 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD126);
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x5CF0); g.pc = 0x36C3; return;
            }
            0x5CF0 => {
                g.tick(16); g.push16(0x5CF3); g.pc = 0x5D55; return;
            }
            0x5CF3 => {
                g.tick(8); g.a = 0x38;
                g.tick(16); g.push16(0x5CF8); g.pc = 0x3EB4; return;
            }
            0x5CF8 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.a = g.read8(0xCD34);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(12); g.write8(0xCF94, g.a);
                g.tick(16); g.push16(0x5D10); g.pc = 0x3914; return;
            }
            0x5D10 => {
                g.tick(8); g.a = 0x80;
                g.tick(12); g.write8(0xCC49, g.a);
                g.tick(16); g.push16(0x5D18); g.pc = 0x391C; return;
            }
            0x5D18 => {
                g.tick(16); g.push16(0x5D1B); g.pc = 0x5DAD; return;
            }
            0x5D1B => {
                g.tick(16); g.push16(0x5D1E); g.pc = 0x5DF9; return;
            }
            0x5D1E => {
                g.tick(16); g.push16(0x5D21); g.pc = 0x16DD; return;
            }
            0x5D21 => {
                g.tick(16); g.push16(0x5D24); g.pc = 0x5D36; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_5d24(g: &mut Gb) {
    loop {
        match g.pc {
            0x5D24 => {
                g.tick(8); g.b = 0x03;
                g.tick(12); g.set_hl(0x6D59);
                g.tick(16); g.push16(0x5D2C); g.pc = 0x3E84; return;
            }
            0x5D2C => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = 0x03;
                g.tick(12);
                g.pc = 0x5D32;
                if g.should_yield() { return; }
                continue;
            }
            0x5D31 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.pc = 0x5D32;
                if g.should_yield() { return; }
            }
            0x5D32 => {
                g.tick(12); g.write8(0xCD12, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D36 => {
                g.tick(16); g.push16(0x5D39); g.pc = 0x3DD8; return;
            }
            0x5D39 => {
                g.tick(16); g.push16(0x5D3C); g.pc = 0x3DC2; return;
            }
            0x5D3C => {
                g.tick(16); g.push16(0x5D3F); g.pc = 0x2F83; return;
            }
            0x5D3F => {
                g.tick(16); g.push16(0x5D42); g.pc = 0x36F8; return;
            }
            0x5D42 => {
                g.tick(16); g.push16(0x5D45); g.pc = 0x3DDB; return;
            }
            0x5D45 => {
                g.tick(16); g.push16(0x5D48); g.pc = 0x1E6F; return;
            }
            0x5D48 => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x5D4D); g.pc = 0x372F; return;
            }
            0x5D4D => {
                g.tick(8); g.b = 0x03;
                g.tick(12); g.set_hl(0x4B62);
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x5D55 => {
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(12); g.a = g.read8(0xCD0F);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCD34);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD272);
                g.tick(12); g.set_bc(0x000B);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x5D6C); g.pc = 0x3A74; return;
            }
            0x5D6C => {
                g.tick(12); g.set_de(0xCD41);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x5D75); g.pc = 0x5DA5; return;
            }
            0x5D75 => {
                g.tick(12); g.set_hl(0x5E2D);
                g.tick(12); g.set_de(0xCD4E);
                g.tick(16); g.push16(0x5D7E); g.pc = 0x5DA5; return;
            }
            0x5D7E => {
                g.tick(12); g.set_de(0xD886);
                g.tick(16); g.push16(0x5D84); g.pc = 0x5DA5; return;
            }
            0x5D84 => {
                g.tick(12); g.set_hl(0xD176);
                g.tick(12); g.set_bc(0x002C);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x5D90); g.pc = 0x3A74; return;
            }
            0x5D90 => {
                g.tick(12); g.set_de(0xCD4C);
                g.tick(12); g.set_bc(0x0002);
                g.tick(16); g.push16(0x5D99); g.pc = 0x5DA5; return;
            }
            0x5D99 => {
                g.tick(16); g.push16(0x5D9C); g.pc = 0x3E6D; return;
            }
            0x5D9C => {
                g.tick(12); g.set_hl(0xFFD3);
                g.tick(12); g.set_de(0xCD59);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x5DA5 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x5DAA); g.pc = 0x00B1; return;
            }
            0x5DAA => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5DAD => {
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x5DB6); g.pc = 0x5DE3; return;
            }
            0x5DB6 => {
                g.tick(12); g.set_hl(0xCD29);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x5DBF); g.pc = 0x00B1; return;
            }
            0x5DBF => {
                g.tick(12); g.set_hl(0xD272);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x5DC8); g.pc = 0x5DE3; return;
            }
            0x5DC8 => {
                g.tick(12); g.set_hl(0x5E2D);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x5DD1); g.pc = 0x00B1; return;
            }
            0x5DD1 => {
                g.tick(12); g.set_hl(0xD176);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x5DDA); g.pc = 0x5DE3; return;
            }
            0x5DDA => {
                g.tick(12); g.set_hl(0xCD59);
                g.tick(12); g.set_bc(0x0002);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x5DE3 => {
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(16); g.push16(0x5DEA); g.pc = 0x3A74; return;
            }
            0x5DEA => {
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5DED => {
                g.tick(12); g.set_hl(0xD736);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.a = 0x10;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x5DF9 => {
                g.tick(12); g.a = g.read8(0xCD34);
                g.tick(8); g.alu_cp(0x26);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E0D;
                    return;
                }
                g.tick(8);
                g.pc = 0x5E00;
                if g.should_yield() { return; }
                continue;
            }
            0x5E00 => {
                g.tick(8); g.alu_cp(0x27);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E0D;
                    return;
                }
                g.tick(8);
                g.pc = 0x5E04;
                if g.should_yield() { return; }
                continue;
            }
            0x5E04 => {
                g.tick(8); g.alu_cp(0x29);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E0D;
                    return;
                }
                g.tick(8);
                g.pc = 0x5E08;
                if g.should_yield() { return; }
                continue;
            }
            0x5E08 => {
                g.tick(8); g.alu_cp(0x93);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5E0D;
                    return;
                }
                g.tick(8);
                g.pc = 0x5E0C;
                if g.should_yield() { return; }
                continue;
            }
            0x5E0C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_5e0d(g: &mut Gb) {
    loop {
        match g.pc {
            0x5E0D => {
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCCD4, g.a);
                g.tick(8); g.a = 0x32;
                g.tick(12); g.write8(0xD12A, g.a);
                g.tick(12); g.set_hl(0x6DB8);
                g.tick(8); g.b = 0x0E;
                g.tick(16); g.push16(0x5E26); g.pc = 0x3E84; return;
            }
            0x5E26 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD12A, g.a);
                g.tick(16);
                g.pc = 0x216B;
                return;
            }
            0x5EB3 => {
                g.tick(16); g.push16(0x5EB6); g.pc = 0x3ED7; return;
            }
            0x5EB6 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EBE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EBB;
                if g.should_yield() { return; }
                continue;
            }
            0x5EBB => {
                g.tick(12); g.a = g.read8(0xCF1B);
                g.pc = 0x5EBE;
                if g.should_yield() { return; }
            }
            0x5EBE => {
                g.tick(8); g.alu_cp(0xFC);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x618B;
                    return;
                }
                g.tick(12);
                g.pc = 0x5EC3;
                if g.should_yield() { return; }
                continue;
            }
            0x5EC3 => {
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.h = 0x00;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(12); g.set_de(0x606B);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.set_de(0x6328);
                g.tick(8); g.push16(g.de());
                g.tick(4); g.pc = g.hl(); return;
            }
            0x5ED3 => {
                g.tick(12); g.set_hl(0x6781);
                g.tick(12); g.set_de(0x6621);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5EDA => {
                g.tick(12); g.set_hl(0x6761);
                g.tick(12); g.set_de(0xCF2C);
                g.tick(12); g.set_bc(0x0010);
                g.tick(16); g.push16(0x5EE6); g.pc = 0x00B1; return;
            }
            0x5EE6 => {
                g.tick(12); g.set_hl(0xD013);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5EF9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5EED;
                if g.should_yield() { return; }
                continue;
            }
            0x5EED => {
                g.tick(12); g.set_hl(0xD16A);
                g.tick(12); g.a = g.read8(0xCC2F);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x5EF9); g.pc = 0x3A74; return;
            }
            0x5EF9 => {
                g.tick(16); g.push16(0x5EFC); g.pc = 0x6093; return;
            }
            0x5EFC => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0xCFD7);
                g.tick(16); g.push16(0x5F03); g.pc = 0x6093; return;
            }
            0x5F03 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0xCF2D);
                g.tick(12); g.a = g.read8(0xCF1C);
                g.tick(8); g.alu_add(0x1F);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCF1D);
                g.tick(8); g.alu_add(0x1F);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCF2C);
                g.tick(12); g.set_de(0x6621);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCF1B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F26 => {
                g.tick(12); g.set_hl(0x6791);
                g.tick(12); g.set_de(0x6611);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F2D => {
                g.tick(12); g.set_hl(0x6761);
                g.tick(12); g.set_de(0xCF2C);
                g.tick(12); g.set_bc(0x0010);
                g.tick(16); g.push16(0x5F39); g.pc = 0x00B1; return;
            }
            0x5F39 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0xBF);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5F42;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F40;
                if g.should_yield() { return; }
                continue;
            }
            0x5F40 => {
                g.tick(8); g.a = 0x01;
                g.pc = 0x5F42;
                if g.should_yield() { return; }
            }
            0x5F42 => {
                g.tick(16); g.push16(0x5F45); g.pc = 0x6094; return;
            }
            0x5F45 => {
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_hl(0xCF2D);
                g.tick(12); g.a = g.read8(0xCF24);
                g.tick(8); g.alu_add(0x1F);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCF2C);
                g.tick(12); g.set_de(0x6641);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F59 => {
                g.tick(12); g.set_hl(0x6771);
                g.tick(12); g.set_de(0xCF2D);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F60 => {
                g.tick(12); g.set_hl(0x67A1);
                g.tick(12); g.set_de(0xCF2C);
                g.tick(12); g.set_bc(0x0010);
                g.tick(16); g.push16(0x5F6C); g.pc = 0x00B1; return;
            }
            0x5F6C => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(16); g.push16(0x5F72); g.pc = 0x6094; return;
            }
            0x5F72 => {
                g.tick(12); g.set_hl(0xCF2F);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCF2C);
                g.tick(12); g.set_de(0x6651);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F7D => {
                g.tick(12); g.set_hl(0x67B1);
                g.tick(12); g.set_de(0x6661);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F84 => {
                g.tick(12); g.set_hl(0x67C1);
                g.tick(12); g.set_de(0x6681);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F8B => {
                g.tick(12); g.set_hl(0x67E1);
                g.tick(12); g.set_de(0x6611);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F92 => {
                g.tick(12); g.set_hl(0x67F1);
                g.tick(12); g.set_de(0x66A1);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F99 => {
                g.tick(12); g.set_hl(0x6801);
                g.tick(12); g.set_de(0x6731);
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xCF1B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5FA5 => {
                g.tick(12); g.set_hl(0x6761);
                g.tick(12); g.set_de(0xCF2C);
                g.tick(12); g.set_bc(0x0010);
                g.tick(16); g.push16(0x5FB1); g.pc = 0x00B1; return;
            }
            0x5FB1 => {
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(8); g.alu_cp(0x0F);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FF2;
                    return;
                }
                g.tick(8);
                g.pc = 0x5FB8;
                if g.should_yield() { return; }
                continue;
            }
            0x5FB8 => {
                g.tick(8); g.alu_cp(0x11);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FF6;
                    return;
                }
                g.tick(8);
                g.pc = 0x5FBC;
                if g.should_yield() { return; }
                continue;
            }
            0x5FBC => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x25);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5FDE;
                    return;
                }
                g.tick(8);
                g.pc = 0x5FC3;
                if g.should_yield() { return; }
                continue;
            }
            0x5FC3 => {
                g.tick(8); g.alu_cp(0xE2);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5FDB;
                    return;
                }
                g.tick(8);
                g.pc = 0x5FC7;
                if g.should_yield() { return; }
                continue;
            }
            0x5FC7 => {
                g.tick(8); g.alu_cp(0xE5);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5FF6;
                    return;
                }
                g.tick(8);
                g.pc = 0x5FCB;
                if g.should_yield() { return; }
                continue;
            }
            0x5FCB => {
                g.tick(8); g.alu_cp(0xF5);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FFA;
                    return;
                }
                g.tick(8);
                g.pc = 0x5FCF;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_5fcf(g: &mut Gb) {
    loop {
        match g.pc {
            0x5FCF => {
                g.tick(8); g.alu_cp(0xF6);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FF6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FD3;
                if g.should_yield() { return; }
                continue;
            }
            0x5FD3 => {
                g.tick(8); g.alu_cp(0xEF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FFD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FD7;
                if g.should_yield() { return; }
                continue;
            }
            0x5FD7 => {
                g.tick(8); g.alu_cp(0xF0);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FFD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FDB;
                if g.should_yield() { return; }
                continue;
            }
            0x5FDB => {
                g.tick(12); g.a = g.read8(0xD364);
                g.pc = 0x5FDE;
                if g.should_yield() { return; }
            }
            0x5FDE => {
                g.tick(8); g.alu_cp(0x0B);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5FE4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5FE2;
                if g.should_yield() { return; }
                continue;
            }
            0x5FE2 => {
                g.tick(8); g.a = 0xFF;
                g.pc = 0x5FE4;
                if g.should_yield() { return; }
            }
            0x5FE4 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0xCF2D);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(12); g.set_de(0x6611);
                g.tick(8); g.a = 0x09;
                g.tick(12); g.write8(0xCF1B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5FF2 => {
                g.tick(8); g.a = 0x18;
                g.tick(12);
                g.pc = 0x5FE4;
                if g.should_yield() { return; }
                continue;
            }
            0x5FF6 => {
                g.tick(8); g.a = 0x22;
                g.tick(12);
                g.pc = 0x5FE4;
                if g.should_yield() { return; }
                continue;
            }
            0x5FFA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12);
                g.pc = 0x5FE4;
                if g.should_yield() { return; }
                continue;
            }
            0x5FFD => {
                g.tick(8); g.a = 0x18;
                g.tick(12);
                g.pc = 0x5FE4;
                if g.should_yield() { return; }
                continue;
            }
            0x6001 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0x6761);
                g.tick(12); g.set_de(0xCF2C);
                g.tick(12); g.set_bc(0x0010);
                g.tick(16); g.push16(0x600E); g.pc = 0x00B1; return;
            }
            0x600E => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = 0x1E;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x601B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6015;
                if g.should_yield() { return; }
                continue;
            }
            0x6015 => {
                g.tick(12); g.a = g.read8(0xCF1C);
                g.tick(16); g.push16(0x601B); g.pc = 0x6094; return;
            }
            0x601B => {
                g.tick(12); g.write8(0xCF2D, g.a);
                g.tick(12); g.set_hl(0xCF2C);
                g.tick(12); g.set_de(0x6611);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6025 => {
                g.tick(12); g.set_hl(0x66F1);
                g.tick(12); g.set_de(0xCC5B);
                g.tick(12); g.set_bc(0x0040);
                g.tick(16); g.push16(0x6031); g.pc = 0x00B1; return;
            }
            0x6031 => {
                g.tick(12); g.set_de(0x608B);
                g.tick(12); g.set_hl(0xCC5D);
                g.tick(12); g.a = g.read8(0xD355);
                g.tick(8); g.c = 0x08;
                g.pc = 0x603C;
                if g.should_yield() { return; }
            }
            0x603C => {
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8); g.push16(g.af());
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x604C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6041;
                if g.should_yield() { return; }
                continue;
            }
            0x6041 => {
                g.tick(8); g.push16(g.bc());
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x6045;
                if g.should_yield() { return; }
            }
            0x6045 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6045;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6049;
                if g.should_yield() { return; }
                continue;
            }
            0x6049 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12);
                g.pc = 0x6051;
                if g.should_yield() { return; }
                continue;
            }
            0x604C => {
                g.tick(4); g.a = g.read8(g.de());
                g.pc = 0x604D;
                if g.should_yield() { return; }
            }
            0x604D => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x604D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6051;
                if g.should_yield() { return; }
                continue;
            }
            0x6051 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x603C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6056;
                if g.should_yield() { return; }
                continue;
            }
            0x6056 => {
                g.tick(12); g.set_hl(0x67D1);
                g.tick(12); g.set_de(0xCC5B);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x605D => {
                g.tick(12); g.set_hl(0x6811);
                g.tick(12); g.set_de(0x6611);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6064 => {
                g.tick(12); g.set_hl(0x6821);
                g.tick(12); g.set_de(0x6751);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6093 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.pc = 0x6094;
                if g.should_yield() { return; }
            }
            0x6094 => {
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60A4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x609A;
                if g.should_yield() { return; }
                continue;
            }
            0x609A => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.a = 0x3A;
                g.tick(16); g.push16(0x60A0); g.pc = 0x3EB4; return;
            }
            0x60A0 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12); g.a = g.read8(0xD11D);
                g.pc = 0x60A4;
                if g.should_yield() { return; }
            }
            0x60A4 => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x6921);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x60AD => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60BD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60B1;
                if g.should_yield() { return; }
                continue;
            }
            0x60B1 => {
                g.tick(12); g.set_hl(0x67E1);
                g.tick(8); g.a = g.read8(0xFFFE);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x61B4;
                    return;
                }
                g.tick(12);
                g.pc = 0x60BA;
                if g.should_yield() { return; }
                continue;
            }
            0x60BA => {
                g.tick(16);
                g.pc = 0x6346;
                return;
            }
            0x60BD => {
                g.tick(12); g.set_hl(0x6811);
                g.tick(8); g.a = g.read8(0xFFFE);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x61B4;
                    return;
                }
                g.tick(12);
                g.pc = 0x60C6;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_60c6(g: &mut Gb) {
    loop {
        match g.pc {
            0x60C6 => {
                g.tick(16); g.push16(0x60C9); g.pc = 0x6346; return;
            }
            0x60C9 => {
                g.tick(12); g.set_hl(0x67E1);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(16); g.push16(0x60D1); g.pc = 0x63FE; return;
            }
            0x60D1 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12); g.write8(0xDEE3, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xDEE4, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x60DD); g.pc = 0x640F; return;
            }
            0x60DD => {
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x60E2); g.pc = 0x6470; return;
            }
            0x60E2 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x60E3 => {
                g.tick(12); g.set_hl(0x6761);
                g.tick(12); g.set_de(0xCF2C);
                g.tick(12); g.set_bc(0x0010);
                g.tick(16); g.push16(0x60EF); g.pc = 0x00B1; return;
            }
            0x60EF => {
                g.tick(16); g.push16(0x60F2); g.pc = 0x613B; return;
            }
            0x60F2 => {
                g.tick(12); g.set_hl(0xCF2D);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCF2F);
                g.tick(8); g.a = 0x26;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCF2C);
                g.tick(8); g.a = g.read8(0xFFFE);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6109;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6104;
                if g.should_yield() { return; }
                continue;
            }
            0x6104 => {
                g.tick(16); g.push16(0x6107); g.pc = 0x61B4; return;
            }
            0x6107 => {
                g.tick(12);
                g.pc = 0x610C;
                if g.should_yield() { return; }
                continue;
            }
            0x6109 => {
                g.tick(16); g.push16(0x610C); g.pc = 0x6346; return;
            }
            0x610C => {
                g.tick(12); g.set_hl(0x6611);
                g.tick(12); g.set_de(0xCF2C);
                g.tick(12); g.set_bc(0x0010);
                g.tick(16); g.push16(0x6118); g.pc = 0x00B1; return;
            }
            0x6118 => {
                g.tick(12); g.set_hl(0xCF2F);
                g.tick(8); g.a = 0x05;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x07;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x06;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x0B;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x0A;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCF2C);
                g.tick(8); g.a = g.read8(0xFFFE);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6137;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6132;
                if g.should_yield() { return; }
                continue;
            }
            0x6132 => {
                g.tick(16); g.push16(0x6135); g.pc = 0x61B4; return;
            }
            0x6135 => {
                g.tick(12);
                g.pc = 0x613A;
                if g.should_yield() { return; }
                continue;
            }
            0x6137 => {
                g.tick(16); g.push16(0x613A); g.pc = 0x6346; return;
            }
            0x613A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x613B => {
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(8); g.alu_cp(0x0F);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6170;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6142;
                if g.should_yield() { return; }
                continue;
            }
            0x6142 => {
                g.tick(8); g.alu_cp(0x11);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6174;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6146;
                if g.should_yield() { return; }
                continue;
            }
            0x6146 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x25);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6168;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x614D;
                if g.should_yield() { return; }
                continue;
            }
            0x614D => {
                g.tick(8); g.alu_cp(0xE2);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6165;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6151;
                if g.should_yield() { return; }
                continue;
            }
            0x6151 => {
                g.tick(8); g.alu_cp(0xE5);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6174;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6155;
                if g.should_yield() { return; }
                continue;
            }
            0x6155 => {
                g.tick(8); g.alu_cp(0xF5);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6178;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6159;
                if g.should_yield() { return; }
                continue;
            }
            0x6159 => {
                g.tick(8); g.alu_cp(0xF6);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6174;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x615D;
                if g.should_yield() { return; }
                continue;
            }
            0x615D => {
                g.tick(8); g.alu_cp(0xEF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x617B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6161;
                if g.should_yield() { return; }
                continue;
            }
            0x6161 => {
                g.tick(8); g.alu_cp(0xF0);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x617B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6165;
                if g.should_yield() { return; }
                continue;
            }
            0x6165 => {
                g.tick(12); g.a = g.read8(0xD364);
                g.pc = 0x6168;
                if g.should_yield() { return; }
            }
            0x6168 => {
                g.tick(8); g.alu_cp(0x0B);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x616E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x616C;
                if g.should_yield() { return; }
                continue;
            }
            0x616C => {
                g.tick(8); g.a = 0xFF;
                g.pc = 0x616E;
                if g.should_yield() { return; }
            }
            0x616E => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6170 => {
                g.tick(8); g.a = 0x18;
                g.tick(12);
                g.pc = 0x616E;
                if g.should_yield() { return; }
                continue;
            }
            0x6174 => {
                g.tick(8); g.a = 0x22;
                g.tick(12);
                g.pc = 0x616E;
                if g.should_yield() { return; }
                continue;
            }
            0x6178 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12);
                g.pc = 0x616E;
                if g.should_yield() { return; }
                continue;
            }
            0x617B => {
                g.tick(8); g.a = 0x18;
                g.tick(12);
                g.pc = 0x616E;
                if g.should_yield() { return; }
                continue;
            }
            0x617F => {
                g.tick(12); g.set_hl(0x66C1);
                g.tick(12); g.set_de(0xCF2D);
                g.tick(12); g.set_bc(0x0030);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x618B => {
                g.tick(12); g.set_hl(0xCF1E);
                g.tick(12); g.a = g.read8(0xCF2C);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.e = 0x05;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x61A4;
                    return;
                }
                g.tick(8);
                g.pc = 0x619D;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

