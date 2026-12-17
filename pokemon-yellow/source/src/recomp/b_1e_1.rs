// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x1E (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_1e_50cb(g: &mut Gb) {
    loop {
        match g.pc {
            0x50CB => {
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.alu_cp(0x10);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50C6;
                    return;
                }
                g.tick(8);
                g.pc = 0x50D3;
                if g.should_yield() { return; }
                continue;
            }
            0x50D3 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x50D8); g.pc = 0x3DDB; return;
            }
            0x50D8 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12);
                g.pc = 0x50C0;
                return;
            }
            0x50DB => {
                g.tick(16); g.push16(0x50DE); g.pc = 0x4F30; return;
            }
            0x50DE => {
                g.tick(8); g.a = 0x98;
                g.tick(16);
                g.pc = 0x2238;
                return;
            }
            0x50E7 => {
                g.tick(12); g.set_de(0x511E);
                g.pc = 0x50EA;
                if g.should_yield() { return; }
            }
            0x50EA => {
                g.tick(12); g.set_hl(0xC300);
                g.tick(12); g.set_bc(0x0004);
                g.pc = 0x50F0;
                if g.should_yield() { return; }
            }
            0x50F0 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x16DD;
                    return;
                }
                g.tick(12);
                g.pc = 0x50F6;
                if g.should_yield() { return; }
                continue;
            }
            0x50F6 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.alu_cp(0x10);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50F0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50FE;
                if g.should_yield() { return; }
                continue;
            }
            0x50FE => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.push16(g.de());
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x0C);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5109;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5105;
                if g.should_yield() { return; }
                continue;
            }
            0x5105 => {
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x510E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5109;
                if g.should_yield() { return; }
                continue;
            }
            0x5109 => {
                g.tick(8); g.a = 0xAE;
                g.tick(16); g.push16(0x510E); g.pc = 0x2238; return;
            }
            0x510E => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.c = 0x05;
                g.tick(16); g.push16(0x5114); g.pc = 0x372F; return;
            }
            0x5114 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = g.read8(0xFFAE);
                g.tick(8); g.alu_sub(0x08);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12);
                g.pc = 0x50EA;
                if g.should_yield() { return; }
                continue;
            }
            0x5127 => {
                g.tick(12); g.set_hl(0xC300);
                g.tick(12); g.set_de(0xC310);
                g.tick(12); g.set_bc(0x0010);
                g.tick(16); g.push16(0x5133); g.pc = 0x00B1; return;
            }
            0x5133 => {
                g.tick(12); g.a = g.read8(0xD086);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(16); g.push16(0x513A); g.pc = 0x4F30; return;
                }
                g.tick(12);
                g.pc = 0x513A;
                if g.should_yield() { return; }
                continue;
            }
            0x513A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x513B => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD086, g.a);
                g.tick(8); g.c = 0x14;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x51BB => {
                g.tick(8); g.c = 0x0A;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x51C0 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.alu_xor(0x01);
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(12); g.set_de(0x51CC);
                g.tick(8); g.push16(g.de());
                g.tick(4); g.pc = g.hl(); return;
            }
            0x51CC => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFF3, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x51D0 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(12); g.a = g.read8(0xCF1A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0x51FC);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51E1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51DE;
                if g.should_yield() { return; }
                continue;
            }
            0x51DE => {
                g.tick(12); g.set_hl(0x5209);
                g.pc = 0x51E1;
                if g.should_yield() { return; }
            }
            0x51E1 => {
                g.tick(8); g.push16(g.hl());
                g.pc = 0x51E2;
                if g.should_yield() { return; }
            }
            0x51E2 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51F1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51E7;
                if g.should_yield() { return; }
                continue;
            }
            0x51E7 => {
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x51EC); g.pc = 0x3021; return;
            }
            0x51EC => {
                g.tick(16); g.push16(0x51EF); g.pc = 0x5216; return;
            }
            0x51EF => {
                g.tick(12);
                g.pc = 0x51E2;
                if g.should_yield() { return; }
                continue;
            }
            0x51F1 => {
                g.tick(12); g.a = g.read8(0xD089);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51E1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51FB;
                if g.should_yield() { return; }
                continue;
            }
            0x51FB => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5216 => {
                g.tick(12); g.a = g.read8(0xD089);
                g.tick(8); g.alu_cp(0x04);
                g.tick(8); g.c = 0x04;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5229;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x521F;
                if g.should_yield() { return; }
                continue;
            }
            0x521F => {
                g.tick(8); g.alu_cp(0x03);
                g.tick(8); g.c = 0x02;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5229;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5225;
                if g.should_yield() { return; }
                continue;
            }
            0x5225 => {
                g.tick(8); g.alu_cp(0x02);
                g.tick(8); g.c = 0x01;
                g.pc = 0x5229;
                if g.should_yield() { return; }
            }
            0x5229 => {
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x522C => {
                g.tick(8); g.a = g.read8(0xFF47);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x1B;
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x5236); g.pc = 0x3021; return;
            }
            0x5236 => {
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x523B); g.pc = 0x372F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_523b(g: &mut Gb) {
    loop {
        match g.pc {
            0x523B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x5241); g.pc = 0x3021; return;
            }
            0x5241 => {
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x5246); g.pc = 0x372F; return;
            }
            0x5246 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x524C); g.pc = 0x3021; return;
            }
            0x524C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x524D => {
                g.tick(12); g.set_bc(0x6F6F);
                g.tick(12);
                g.pc = 0x5273;
                if g.should_yield() { return; }
                continue;
            }
            0x5252 => {
                g.tick(12); g.set_bc(0xF9F4);
                g.tick(12);
                g.pc = 0x5273;
                if g.should_yield() { return; }
                continue;
            }
            0x5261 => {
                g.tick(12); g.set_bc(0xE4E4);
                g.tick(12);
                g.pc = 0x5273;
                if g.should_yield() { return; }
                continue;
            }
            0x526B => {
                g.tick(12); g.set_bc(0x9090);
                g.tick(12);
                g.pc = 0x5273;
                if g.should_yield() { return; }
                continue;
            }
            0x5273 => {
                g.tick(12); g.a = g.read8(0xCF1A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(4); let v_t = g.b; g.a = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x527B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x527A;
                if g.should_yield() { return; }
                continue;
            }
            0x527A => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.pc = 0x527B;
                if g.should_yield() { return; }
            }
            0x527B => {
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x5280); g.pc = 0x3021; return;
            }
            0x5280 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5283 => {
                g.tick(8); g.a = 0x21;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x5288 => {
                g.tick(8); g.b = 0x08;
                g.pc = 0x528A;
                if g.should_yield() { return; }
            }
            0x528A => {
                g.tick(8); g.a = 0x24;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x528F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(16); g.push16(0x5296); g.pc = 0x420B; return;
            }
            0x5296 => {
                g.tick(8); g.d = 0x20;
                g.tick(8); g.a = 0xF0;
                g.tick(12); g.write8(0xD080, g.a);
                g.tick(8); g.a = 0x71;
                g.tick(12); g.write8(0xD09E, g.a);
                g.pc = 0x52A2;
                if g.should_yield() { return; }
            }
            0x52A2 => {
                g.tick(8); g.a = 0x10;
                g.tick(12); g.write8(0xD081, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(16); g.push16(0x52AF); g.pc = 0x52C0; return;
            }
            0x52AF => {
                g.tick(8); g.a = 0x18;
                g.tick(12); g.write8(0xD081, g.a);
                g.tick(8); g.a = 0x20;
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(16); g.push16(0x52BC); g.pc = 0x52C0; return;
            }
            0x52BC => {
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52A2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52BF;
                if g.should_yield() { return; }
                continue;
            }
            0x52BF => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x52C0 => {
                g.tick(12); g.set_hl(0xC300);
                g.pc = 0x52C3;
                if g.should_yield() { return; }
            }
            0x52C3 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xDEF4, g.a);
                g.tick(12); g.a = g.read8(0xD081);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x28);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x52D7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52D0;
                if g.should_yield() { return; }
                continue;
            }
            0x52D0 => {
                g.tick(12); g.a = g.read8(0xDEF4);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xDEF4, g.a);
                g.pc = 0x52D7;
                if g.should_yield() { return; }
            }
            0x52D7 => {
                g.tick(12); g.a = g.read8(0xD080);
                g.tick(8); g.alu_add(0x1B);
                g.tick(12); g.write8(0xD080, g.a);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x58);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x52EE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52E4;
                if g.should_yield() { return; }
                continue;
            }
            0x52E4 => {
                g.tick(12); g.a = g.read8(0xDEF4);
                g.tick(8); g.alu_add(0x02);
                g.tick(8); g.alu_and(0x03);
                g.tick(12); g.write8(0xDEF4, g.a);
                g.pc = 0x52EE;
                if g.should_yield() { return; }
            }
            0x52EE => {
                g.tick(12); g.a = g.read8(0xD09E);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xDEF4);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD080);
                g.tick(8); g.alu_cp(0x90);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x52C3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52FD;
                if g.should_yield() { return; }
                continue;
            }
            0x52FD => {
                g.tick(8); g.alu_sub(0xA8);
                g.tick(12); g.write8(0xD080, g.a);
                g.tick(12); g.a = g.read8(0xD081);
                g.tick(8); g.alu_add(0x10);
                g.tick(12); g.write8(0xD081, g.a);
                g.tick(8); g.alu_cp(0x70);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x52C3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x530E;
                if g.should_yield() { return; }
                continue;
            }
            0x530E => {
                g.tick(16); g.push16(0x5311); g.pc = 0x4F30; return;
            }
            0x5311 => {
                g.tick(16);
                g.pc = 0x1E64;
                return;
            }
            0x5314 => {
                g.tick(8); g.c = 0x07;
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0xC419);
                g.tick(12); g.set_de(0xC405);
                g.tick(8); g.a = 0x30;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x532B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5323;
                if g.should_yield() { return; }
                continue;
            }
            0x5323 => {
                g.tick(12); g.set_hl(0xC3C0);
                g.tick(12); g.set_de(0xC3AC);
                g.tick(8); g.a = 0xFF;
                g.pc = 0x532B;
                if g.should_yield() { return; }
            }
            0x532B => {
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(16);
                g.pc = 0x5359;
                return;
            }
            0x5331 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x5335); g.pc = 0x599E; return;
            }
            0x5335 => {
                g.tick(16); g.push16(0x5338); g.pc = 0x597C; return;
            }
            0x5338 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x533D); g.pc = 0x5C0A; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_533d(g: &mut Gb) {
    loop {
        match g.pc {
            0x533D => {
                g.tick(16); g.push16(0x5340); g.pc = 0x3DDB; return;
            }
            0x5340 => {
                g.tick(16); g.push16(0x5343); g.pc = 0x595D; return;
            }
            0x5343 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5335;
                    return;
                }
                g.tick(8);
                g.pc = 0x5348;
                if g.should_yield() { return; }
                continue;
            }
            0x5348 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5349 => {
                g.tick(8); g.e = 0x08;
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD08A, g.a);
                g.tick(16);
                g.pc = 0x56C7;
                return;
            }
            0x5353 => {
                g.tick(12); g.set_hl(0x5349);
                g.tick(16);
                g.pc = 0x51C0;
                return;
            }
            0x5359 => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.b = 0x06;
                g.pc = 0x535E;
                if g.should_yield() { return; }
            }
            0x535E => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x0007);
                g.tick(16); g.push16(0x5367); g.pc = 0x00B1; return;
            }
            0x5367 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0028);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x535E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5371;
                if g.should_yield() { return; }
                continue;
            }
            0x5371 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0xC47D);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x537C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5379;
                if g.should_yield() { return; }
                continue;
            }
            0x5379 => {
                g.tick(12); g.set_hl(0xC424);
                g.pc = 0x537C;
                if g.should_yield() { return; }
            }
            0x537C => {
                g.tick(12); g.a = g.read8(0xD09E);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(8); g.c = 0x07;
                g.pc = 0x5385;
                if g.should_yield() { return; }
            }
            0x5385 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_add(0x07);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5385;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x538B;
                if g.should_yield() { return; }
                continue;
            }
            0x538B => {
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x5390); g.pc = 0x372F; return;
            }
            0x5390 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5359;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5396;
                if g.should_yield() { return; }
                continue;
            }
            0x5396 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5397 => {
                g.tick(8); g.a = 0x10;
                g.tick(12); g.write8(0xD080, g.a);
                g.tick(8); g.a = 0x30;
                g.tick(12); g.write8(0xD081, g.a);
                g.tick(12); g.set_hl(0xC300);
                g.tick(8); g.d = 0x00;
                g.tick(8); g.c = 0x07;
                g.pc = 0x53A8;
                if g.should_yield() { return; }
            }
            0x53A8 => {
                g.tick(12); g.a = g.read8(0xD081);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.b = 0x05;
                g.pc = 0x53AE;
                if g.should_yield() { return; }
            }
            0x53AE => {
                g.tick(16); g.push16(0x53B1); g.pc = 0x53C3; return;
            }
            0x53B1 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53AE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53B5;
                if g.should_yield() { return; }
                continue;
            }
            0x53B5 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x53B7;
                if g.should_yield() { return; }
                continue;
            }
            0x53B7 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12); g.a = g.read8(0xD080);
                g.tick(8); g.alu_add(0x08);
                g.tick(12); g.write8(0xD080, g.a);
                g.tick(12);
                g.pc = 0x53A8;
                if g.should_yield() { return; }
                continue;
            }
            0x53C3 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xDEF4, g.a);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.alu_add(0x08);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x28);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x53D8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53D1;
                if g.should_yield() { return; }
                continue;
            }
            0x53D1 => {
                g.tick(12); g.a = g.read8(0xDEF4);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xDEF4, g.a);
                g.pc = 0x53D8;
                if g.should_yield() { return; }
            }
            0x53D8 => {
                g.tick(12); g.a = g.read8(0xD080);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x58);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x53E8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53E0;
                if g.should_yield() { return; }
                continue;
            }
            0x53E0 => {
                g.tick(12); g.a = g.read8(0xDEF4);
                g.tick(8); g.alu_add(0x02);
                g.tick(12); g.write8(0xDEF4, g.a);
                g.pc = 0x53E8;
                if g.should_yield() { return; }
            }
            0x53E8 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xDEF4);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x53F1 => {
                g.tick(12); g.set_de(0x0004);
                g.pc = 0x53F4;
                if g.should_yield() { return; }
            }
            0x53F4 => {
                g.tick(12); g.a = g.read8(0xD089);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.alu_cp(0xA8);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5402;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53FE;
                if g.should_yield() { return; }
                continue;
            }
            0x53FE => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.a = 0xA0;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.pc = 0x5402;
                if g.should_yield() { return; }
            }
            0x5402 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53F4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5407;
                if g.should_yield() { return; }
                continue;
            }
            0x5407 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x540A => {
                g.tick(12); g.set_de(0x0004);
                g.pc = 0x540D;
                if g.should_yield() { return; }
            }
            0x540D => {
                g.tick(12); g.a = g.read8(0xD089);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.alu_cp(0x70);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x541B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5417;
                if g.should_yield() { return; }
                continue;
            }
            0x5417 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.a = 0xA0;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.pc = 0x541B;
                if g.should_yield() { return; }
            }
            0x541B => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x540D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5420;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_5420(g: &mut Gb) {
    loop {
        match g.pc {
            0x5420 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5421 => {
                g.tick(12); g.set_hl(0x5427);
                g.tick(16);
                g.pc = 0x51C0;
                return;
            }
            0x5427 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.c = 0x06;
                g.pc = 0x542A;
                if g.should_yield() { return; }
            }
            0x542A => {
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x542E); g.pc = 0x595D; return;
            }
            0x542E => {
                g.tick(8); g.c = 0x05;
                g.tick(16); g.push16(0x5433); g.pc = 0x372F; return;
            }
            0x5433 => {
                g.tick(16); g.push16(0x5436); g.pc = 0x5456; return;
            }
            0x5436 => {
                g.tick(8); g.c = 0x05;
                g.tick(16); g.push16(0x543B); g.pc = 0x372F; return;
            }
            0x543B => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x542A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x543F;
                if g.should_yield() { return; }
                continue;
            }
            0x543F => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5441 => {
                g.tick(12); g.a = g.read8(0xD013);
                g.tick(12); g.write8(0xCEEA, g.a);
                g.tick(12); g.a = g.read8(0xCFE4);
                g.tick(12); g.write8(0xCEE9, g.a);
                g.tick(16);
                g.pc = 0x58D4;
                return;
            }
            0x5450 => {
                g.tick(12); g.set_hl(0x5441);
                g.tick(16);
                g.pc = 0x51C0;
                return;
            }
            0x5456 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x545A); g.pc = 0x599E; return;
            }
            0x545A => {
                g.tick(16); g.push16(0x545D); g.pc = 0x597C; return;
            }
            0x545D => {
                g.tick(16); g.push16(0x5460); g.pc = 0x5C0A; return;
            }
            0x5460 => {
                g.tick(16);
                g.pc = 0x3DDB;
                return;
            }
            0x5463 => {
                g.tick(12); g.set_hl(0x5456);
                g.tick(16);
                g.pc = 0x51C0;
                return;
            }
            0x5469 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0xC404);
                g.tick(12); g.set_de(0xC406);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x547A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5474;
                if g.should_yield() { return; }
                continue;
            }
            0x5474 => {
                g.tick(12); g.set_hl(0xC3AB);
                g.tick(12); g.set_de(0xC3AD);
                g.pc = 0x547A;
                if g.should_yield() { return; }
            }
            0x547A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.c = 0x10;
                g.pc = 0x547D;
                if g.should_yield() { return; }
            }
            0x547D => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x5489); g.pc = 0x599E; return;
            }
            0x5489 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x548D); g.pc = 0x5C0A; return;
            }
            0x548D => {
                g.tick(16); g.push16(0x5490); g.pc = 0x3DDB; return;
            }
            0x5490 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0709);
                g.tick(16); g.push16(0x5497); g.pc = 0x1692; return;
            }
            0x5497 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x549B); g.pc = 0x599E; return;
            }
            0x549B => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x549F); g.pc = 0x5C0A; return;
            }
            0x549F => {
                g.tick(16); g.push16(0x54A2); g.pc = 0x3DDB; return;
            }
            0x54A2 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0709);
                g.tick(16); g.push16(0x54A9); g.pc = 0x1692; return;
            }
            0x54A9 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x547D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54B0;
                if g.should_yield() { return; }
                continue;
            }
            0x54B0 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x54B1 => {
                g.tick(16); g.push16(0x54B4); g.pc = 0x595D; return;
            }
            0x54B4 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0xC406);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54BF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54BC;
                if g.should_yield() { return; }
                continue;
            }
            0x54BC => {
                g.tick(12); g.set_hl(0xC3AB);
                g.pc = 0x54BF;
                if g.should_yield() { return; }
            }
            0x54BF => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x54C4); g.pc = 0x599E; return;
            }
            0x54C4 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x54C8); g.pc = 0x5C0A; return;
            }
            0x54C8 => {
                g.tick(8); g.c = 0x03;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x54CD => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = 0x66;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54D6;
                    return;
                }
                g.tick(8);
                g.pc = 0x54D4;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_54d4(g: &mut Gb) {
    loop {
        match g.pc {
            0x54D4 => {
                g.tick(8); g.a = 0x0B;
                g.pc = 0x54D6;
                if g.should_yield() { return; }
            }
            0x54D6 => {
                g.tick(16); g.push16(0x54D9); g.pc = 0x5968; return;
            }
            0x54D9 => {
                g.tick(16);
                g.pc = 0x5456;
                return;
            }
            0x54DC => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54ED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54E1;
                if g.should_yield() { return; }
                continue;
            }
            0x54E1 => {
                g.tick(8); g.a = 0xD8;
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(8); g.a = 0x50;
                g.tick(12); g.write8(0xD08A, g.a);
                g.tick(12);
                g.pc = 0x54F4;
                if g.should_yield() { return; }
                continue;
            }
            0x54ED => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD089, g.a);
                g.tick(12); g.write8(0xD08A, g.a);
                g.pc = 0x54F4;
                if g.should_yield() { return; }
            }
            0x54F4 => {
                g.tick(8); g.d = 0x7A;
                g.tick(8); g.c = 0x03;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x54FC); g.pc = 0x5943; return;
            }
            0x54FC => {
                g.tick(12); g.set_hl(0x5545);
                g.pc = 0x54FF;
                if g.should_yield() { return; }
            }
            0x54FF => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.c = 0x03;
                g.tick(12); g.set_de(0xC300);
                g.pc = 0x5505;
                if g.should_yield() { return; }
            }
            0x5505 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x553E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x550A;
                if g.should_yield() { return; }
                continue;
            }
            0x550A => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xDEF4, g.a);
                g.tick(12); g.a = g.read8(0xD089);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD08A);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.alu_cp(0x58);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5524;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x551F;
                if g.should_yield() { return; }
                continue;
            }
            0x551F => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xDEF4, g.a);
                g.pc = 0x5524;
                if g.should_yield() { return; }
            }
            0x5524 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_and(0xF0);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xDEF4);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5505;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5534;
                if g.should_yield() { return; }
                continue;
            }
            0x5534 => {
                g.tick(8); g.c = 0x05;
                g.tick(16); g.push16(0x5539); g.pc = 0x372F; return;
            }
            0x5539 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x54FF;
                if g.should_yield() { return; }
                continue;
            }
            0x553E => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x5542); g.pc = 0x4F30; return;
            }
            0x5542 => {
                g.tick(16);
                g.pc = 0x522C;
                return;
            }
            0x5570 => {
                g.tick(8); g.c = 0x04;
                g.pc = 0x5572;
                if g.should_yield() { return; }
            }
            0x5572 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5580;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5578;
                if g.should_yield() { return; }
                continue;
            }
            0x5578 => {
                g.tick(12); g.set_hl(0xC3B0);
                g.tick(12); g.set_de(0xC3AE);
                g.tick(12);
                g.pc = 0x5586;
                if g.should_yield() { return; }
                continue;
            }
            0x5580 => {
                g.tick(12); g.set_hl(0xC409);
                g.tick(12); g.set_de(0xC407);
                g.pc = 0x5586;
                if g.should_yield() { return; }
            }
            0x5586 => {
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(16); g.push16(0x558E); g.pc = 0x55A3; return;
            }
            0x558E => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(16); g.push16(0x5597); g.pc = 0x55A3; return;
            }
            0x5597 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5572;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x559B;
                if g.should_yield() { return; }
                continue;
            }
            0x559B => {
                g.tick(16); g.push16(0x559E); g.pc = 0x595D; return;
            }
            0x559E => {
                g.tick(8); g.c = 0x02;
                g.tick(16);
                g.pc = 0x1E64;
                return;
            }
            0x55A3 => {
                g.tick(8); g.c = 0x07;
                g.pc = 0x55A5;
                if g.should_yield() { return; }
            }
            0x55A5 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.c = 0x03;
                g.tick(12); g.a = g.read8(0xD09E);
                g.tick(8); g.alu_cp(0x00);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55B6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55B0;
                if g.should_yield() { return; }
                continue;
            }
            0x55B0 => {
                g.tick(16); g.push16(0x55B3); g.pc = 0x59B7; return;
            }
            0x55B3 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(12);
                g.pc = 0x55BA;
                if g.should_yield() { return; }
                continue;
            }
            0x55B6 => {
                g.tick(16); g.push16(0x55B9); g.pc = 0x59BE; return;
            }
            0x55B9 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x55BA;
                if g.should_yield() { return; }
            }
            0x55BA => {
                g.tick(8); g.write8(g.hl(), 0x7F);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0x0014);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55A5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55C5;
                if g.should_yield() { return; }
                continue;
            }
            0x55C5 => {
                g.tick(16);
                g.pc = 0x3DDB;
                return;
            }
            0x55C8 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55D2;
                    return;
                }
                g.tick(8);
                g.pc = 0x55CD;
                if g.should_yield() { return; }
                continue;
            }
            0x55CD => {
                g.tick(12); g.set_bc(0x0080);
                g.tick(12);
                g.pc = 0x55D5;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_55d2(g: &mut Gb) {
    loop {
        match g.pc {
            0x55D2 => {
                g.tick(12); g.set_bc(0x3028);
                g.pc = 0x55D5;
                if g.should_yield() { return; }
            }
            0x55D5 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xD081, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xD080, g.a);
                g.tick(12); g.set_bc(0x0501);
                g.tick(16); g.push16(0x55E3); g.pc = 0x55E6; return;
            }
            0x55E3 => {
                g.tick(16);
                g.pc = 0x4F30;
                return;
            }
            0x55E6 => {
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(16); g.push16(0x55EE); g.pc = 0x420B; return;
            }
            0x55EE => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.d = 0x7A;
                g.tick(12); g.set_hl(0xC300);
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xD081);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.pc = 0x55F9;
                if g.should_yield() { return; }
            }
            0x55F9 => {
                g.tick(16); g.push16(0x55FC); g.pc = 0x53C3; return;
            }
            0x55FC => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55F9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55FF;
                if g.should_yield() { return; }
                continue;
            }
            0x55FF => {
                g.tick(16); g.push16(0x5602); g.pc = 0x1E64; return;
            }
            0x5602 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xD089, g.a);
                g.pc = 0x5607;
                if g.should_yield() { return; }
            }
            0x5607 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xC300);
                g.pc = 0x560B;
                if g.should_yield() { return; }
            }
            0x560B => {
                g.tick(12); g.a = g.read8(0xD081);
                g.tick(8); g.alu_add(0x08);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x561A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5615;
                if g.should_yield() { return; }
                continue;
            }
            0x5615 => {
                g.tick(8); g.alu_add(0xFC);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x5623;
                if g.should_yield() { return; }
                continue;
            }
            0x561A => {
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(12); g.a = g.read8(0xD089);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD089, g.a);
                g.pc = 0x5623;
                if g.should_yield() { return; }
            }
            0x5623 => {
                g.tick(12); g.set_de(0x0004);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x560B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x562A;
                if g.should_yield() { return; }
                continue;
            }
            0x562A => {
                g.tick(16); g.push16(0x562D); g.pc = 0x372F; return;
            }
            0x562D => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12); g.a = g.read8(0xD089);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5607;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5634;
                if g.should_yield() { return; }
                continue;
            }
            0x5634 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5635 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0x5660);
                g.tick(8); g.a = 0x50;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5644;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x563F;
                if g.should_yield() { return; }
                continue;
            }
            0x563F => {
                g.tick(12); g.set_hl(0x5667);
                g.tick(8); g.a = 0x28;
                g.pc = 0x5644;
                if g.should_yield() { return; }
            }
            0x5644 => {
                g.tick(12); g.write8(0xCD3D, g.a);
                g.pc = 0x5647;
                if g.should_yield() { return; }
            }
            0x5647 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(12); g.write8(0xD081, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4F30;
                    return;
                }
                g.tick(12);
                g.pc = 0x5653;
                if g.should_yield() { return; }
                continue;
            }
            0x5653 => {
                g.tick(12); g.write8(0xD080, g.a);
                g.tick(12); g.set_bc(0x0401);
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x565D); g.pc = 0x55E6; return;
            }
            0x565D => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x5647;
                if g.should_yield() { return; }
                continue;
            }
            0x566E => {
                g.tick(12); g.set_hl(0xC6E8);
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_bc(0x0310);
                g.tick(16); g.push16(0x5679); g.pc = 0x166E; return;
            }
            0x5679 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0x0194);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12); g.set_de(0x5693);
                g.tick(8); g.c = 0x05;
                g.pc = 0x5683;
                if g.should_yield() { return; }
            }
            0x5683 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5683;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x568A;
                if g.should_yield() { return; }
                continue;
            }
            0x568A => {
                g.tick(16); g.push16(0x568D); g.pc = 0x5721; return;
            }
            0x568D => {
                g.tick(16); g.push16(0x5690); g.pc = 0x3DDB; return;
            }
            0x5690 => {
                g.tick(16);
                g.pc = 0x5456;
                return;
            }
            0x5698 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.c = 0x02;
                g.pc = 0x569C;
                if g.should_yield() { return; }
            }
            0x569C => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x56A1); g.pc = 0x595D; return;
            }
            0x56A1 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x56A6); g.pc = 0x599E; return;
            }
            0x56A6 => {
                g.tick(16); g.push16(0x56A9); g.pc = 0x597C; return;
            }
            0x56A9 => {
                g.tick(16); g.push16(0x56AC); g.pc = 0x5C0A; return;
            }
            0x56AC => {
                g.tick(8); g.c = 0x08;
                g.tick(16); g.push16(0x56B1); g.pc = 0x372F; return;
            }
            0x56B1 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x569C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56B7;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_56b7(g: &mut Gb) {
    loop {
        match g.pc {
            0x56B7 => {
                g.tick(16); g.push16(0x56BA); g.pc = 0x595D; return;
            }
            0x56BA => {
                g.tick(12); g.set_hl(0xC6E8);
                g.tick(12); g.set_bc(0x0310);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x56C4); g.pc = 0x166E; return;
            }
            0x56C4 => {
                g.tick(16);
                g.pc = 0x5721;
                if g.should_yield() { return; }
                continue;
            }
            0x56C7 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56D1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56CC;
                if g.should_yield() { return; }
                continue;
            }
            0x56CC => {
                g.tick(12); g.set_hl(0xC3AC);
                g.tick(12);
                g.pc = 0x56D4;
                if g.should_yield() { return; }
                continue;
            }
            0x56D1 => {
                g.tick(12); g.set_hl(0xC404);
                g.pc = 0x56D4;
                if g.should_yield() { return; }
            }
            0x56D4 => {
                g.tick(8); g.d = 0x08;
                g.pc = 0x56D6;
                if g.should_yield() { return; }
            }
            0x56D6 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.b = 0x07;
                g.pc = 0x56D9;
                if g.should_yield() { return; }
            }
            0x56D9 => {
                g.tick(8); g.c = 0x08;
                g.pc = 0x56DB;
                if g.should_yield() { return; }
            }
            0x56DB => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56E5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56E0;
                if g.should_yield() { return; }
                continue;
            }
            0x56E0 => {
                g.tick(16); g.push16(0x56E3); g.pc = 0x570B; return;
            }
            0x56E3 => {
                g.tick(12);
                g.pc = 0x56E8;
                if g.should_yield() { return; }
                continue;
            }
            0x56E5 => {
                g.tick(16); g.push16(0x56E8); g.pc = 0x5702; return;
            }
            0x56E8 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56DB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56EC;
                if g.should_yield() { return; }
                continue;
            }
            0x56EC => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_de(0x000C);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56D9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56F5;
                if g.should_yield() { return; }
                continue;
            }
            0x56F5 => {
                g.tick(12); g.a = g.read8(0xD08A);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16); g.push16(0x56FC); g.pc = 0x372F; return;
            }
            0x56FC => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56D6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5701;
                if g.should_yield() { return; }
                continue;
            }
            0x5701 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5702 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_add(0x07);
                g.tick(8); g.alu_cp(0x62);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5708;
                if g.should_yield() { return; }
                continue;
            }
            0x5708 => {
                g.tick(8); g.a = 0x7F;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x570B => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_sub(0x07);
                g.tick(8); g.alu_cp(0x30);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5711;
                if g.should_yield() { return; }
                continue;
            }
            0x5711 => {
                g.tick(8); g.a = 0x7F;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5714 => {
                g.tick(8); g.e = 0x04;
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD08A, g.a);
                g.tick(16); g.push16(0x571E); g.pc = 0x56C7; return;
            }
            0x571E => {
                g.tick(16);
                g.pc = 0x3DDB;
                return;
            }
            0x5721 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0x9310);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x572C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5729;
                if g.should_yield() { return; }
                continue;
            }
            0x5729 => {
                g.tick(12); g.set_hl(0x9000);
                g.pc = 0x572C;
                if g.should_yield() { return; }
            }
            0x572C => {
                g.tick(12); g.set_de(0xC6E8);
                g.tick(12); g.set_bc(0x0031);
                g.tick(16);
                g.pc = 0x15FE;
                return;
            }
            0x5735 => {
                g.tick(12); g.set_hl(0x9800);
                g.tick(16); g.push16(0x573B); g.pc = 0x5FAE; return;
            }
            0x573B => {
                g.tick(16); g.push16(0x573E); g.pc = 0x3DDB; return;
            }
            0x573E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.a = 0x90;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(8); g.d = 0x80;
                g.tick(8); g.e = 0x8F;
                g.tick(8); g.c = 0xFF;
                g.tick(12); g.set_hl(0x578E);
                g.pc = 0x574E;
                if g.should_yield() { return; }
            }
            0x574E => {
                g.tick(8); g.push16(g.hl());
                g.pc = 0x574F;
                if g.should_yield() { return; }
            }
            0x574F => {
                g.tick(16); g.push16(0x5752); g.pc = 0x577D; return;
            }
            0x5752 => {
                g.tick(8); g.a = g.read8(0xFF44);
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x574F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5757;
                if g.should_yield() { return; }
                continue;
            }
            0x5757 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5760;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x575D;
                if g.should_yield() { return; }
                continue;
            }
            0x575D => {
                g.tick(12); g.set_hl(0x578E);
                g.pc = 0x5760;
                if g.should_yield() { return; }
            }
            0x5760 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x574E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5763;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_5763(g: &mut Gb) {
    loop {
        match g.pc {
            0x5763 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(16); g.push16(0x5769); g.pc = 0x36EC; return;
            }
            0x5769 => {
                g.tick(16); g.push16(0x576C); g.pc = 0x16DD; return;
            }
            0x576C => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x5773); g.pc = 0x3DDB; return;
            }
            0x5773 => {
                g.tick(16); g.push16(0x5776); g.pc = 0x36F8; return;
            }
            0x5776 => {
                g.tick(12); g.set_hl(0x9C00);
                g.tick(16); g.push16(0x577C); g.pc = 0x5FAE; return;
            }
            0x577C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x577D => {
                g.tick(8); g.a = g.read8(0xFF41);
                g.tick(8); g.alu_and(0x03);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x577D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5783;
                if g.should_yield() { return; }
                continue;
            }
            0x5783 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF43, g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x578A;
                if g.should_yield() { return; }
                continue;
            }
            0x578A => {
                g.tick(12); g.set_hl(0x578E);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x57AF => {
                g.tick(12); g.set_hl(0xC6E8);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_bc(0x0310);
                g.tick(16); g.push16(0x57B9); g.pc = 0x166E; return;
            }
            0x57B9 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57E4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57BE;
                if g.should_yield() { return; }
                continue;
            }
            0x57BE => {
                g.tick(12); g.set_hl(0x4B71);
                g.tick(12); g.set_de(0xC808);
                g.tick(16); g.push16(0x57C7); g.pc = 0x580E; return;
            }
            0x57C7 => {
                g.tick(12); g.set_hl(0x4B81);
                g.tick(12); g.set_de(0xC878);
                g.tick(16); g.push16(0x57D0); g.pc = 0x580E; return;
            }
            0x57D0 => {
                g.tick(12); g.set_hl(0x4B91);
                g.tick(12); g.set_de(0xC818);
                g.tick(16); g.push16(0x57D9); g.pc = 0x580E; return;
            }
            0x57D9 => {
                g.tick(12); g.set_hl(0x4BA1);
                g.tick(12); g.set_de(0xC888);
                g.tick(16); g.push16(0x57E2); g.pc = 0x580E; return;
            }
            0x57E2 => {
                g.tick(12);
                g.pc = 0x5808;
                if g.should_yield() { return; }
                continue;
            }
            0x57E4 => {
                g.tick(12); g.set_hl(0x4BB1);
                g.tick(12); g.set_de(0xC878);
                g.tick(16); g.push16(0x57ED); g.pc = 0x580E; return;
            }
            0x57ED => {
                g.tick(12); g.set_hl(0x4BC1);
                g.tick(12); g.set_de(0xC8E8);
                g.tick(16); g.push16(0x57F6); g.pc = 0x580E; return;
            }
            0x57F6 => {
                g.tick(12); g.set_hl(0x4BD1);
                g.tick(12); g.set_de(0xC888);
                g.tick(16); g.push16(0x57FF); g.pc = 0x580E; return;
            }
            0x57FF => {
                g.tick(12); g.set_hl(0x4BE1);
                g.tick(12); g.set_de(0xC8F8);
                g.tick(16); g.push16(0x5808); g.pc = 0x580E; return;
            }
            0x5808 => {
                g.tick(16); g.push16(0x580B); g.pc = 0x5721; return;
            }
            0x580B => {
                g.tick(16);
                g.pc = 0x5456;
                return;
            }
            0x580E => {
                g.tick(12); g.set_bc(0x0010);
                g.tick(8); g.a = 0x05;
                g.tick(16);
                g.pc = 0x009D;
                return;
            }
            0x5816 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0xCCF7);
                g.tick(12); g.set_de(0xD061);
                g.tick(12); g.set_bc(0xCFD1);
                g.tick(12); g.a = g.read8(0xD062);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5833;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5827;
                if g.should_yield() { return; }
                continue;
            }
            0x5827 => {
                g.tick(12); g.set_hl(0xCCF3);
                g.tick(12); g.set_de(0xD066);
                g.tick(12); g.set_bc(0xCFCB);
                g.tick(12); g.a = g.read8(0xD067);
                g.pc = 0x5833;
                if g.should_yield() { return; }
            }
            0x5833 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x583F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x583A;
                if g.should_yield() { return; }
                continue;
            }
            0x583A => {
                g.tick(16); g.push16(0x583D); g.pc = 0x5331; return;
            }
            0x583D => {
                g.tick(12);
                g.pc = 0x5842;
                if g.should_yield() { return; }
                continue;
            }
            0x583F => {
                g.tick(16); g.push16(0x5842); g.pc = 0x5349; return;
            }
            0x5842 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5853;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x584A;
                if g.should_yield() { return; }
                continue;
            }
            0x584A => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(8); g.alu_cp(0x13);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x585E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x584F;
                if g.should_yield() { return; }
                continue;
            }
            0x584F => {
                g.tick(8); g.alu_cp(0x5B);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x585E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5853;
                if g.should_yield() { return; }
                continue;
            }
            0x5853 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x566E;
                    return;
                }
                g.tick(12);
                g.pc = 0x5858;
                if g.should_yield() { return; }
                continue;
            }
            0x5858 => {
                g.tick(16); g.push16(0x585B); g.pc = 0x5441; return;
            }
            0x585B => {
                g.tick(16);
                g.pc = 0x5456;
                return;
            }
            0x585E => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x587B;
                    return;
                }
                g.tick(8);
                g.pc = 0x5863;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

