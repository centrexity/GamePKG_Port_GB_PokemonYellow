// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x1D (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_1d_5085(g: &mut Gb) {
    loop {
        match g.pc {
            0x5085 => {
                g.tick(8); g.a = 0x0C;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x508C); g.pc = 0x2817; return;
            }
            0x508C => {
                g.tick(12); g.set_hl(0xD355);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD729);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD799);
                g.tick(8); g.alu_or(0xFC);
                g.tick(12); g.write8(0xD799, g.a);
                g.tick(12); g.set_hl(0xD79A);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x4F3A;
                return;
            }
            0x50C3 => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x50CB); g.pc = 0x3306; return;
            }
            0x50CB => {
                g.tick(16); g.push16(0x50CE); g.pc = 0x3273; return;
            }
            0x50CE => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xCF13);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50E0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50DC;
                if g.should_yield() { return; }
                continue;
            }
            0x50DC => {
                g.tick(8); g.a = 0x02;
                g.tick(12);
                g.pc = 0x50E2;
                if g.should_yield() { return; }
                continue;
            }
            0x50E0 => {
                g.tick(8); g.a = 0x03;
                g.pc = 0x50E2;
                if g.should_yield() { return; }
            }
            0x50E2 => {
                g.tick(12); g.write8(0xD65D, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x50EC => {
                g.tick(12); g.a = g.read8(0xD799);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5109;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50F3;
                if g.should_yield() { return; }
                continue;
            }
            0x50F3 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5100;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50F7;
                if g.should_yield() { return; }
                continue;
            }
            0x50F7 => {
                if g.flag_z() {
                    g.tick(16); g.push16(0x50FA); g.pc = 0x5063; return;
                }
                g.tick(12);
                g.pc = 0x50FA;
                if g.should_yield() { return; }
                continue;
            }
            0x50FA => {
                g.tick(16); g.push16(0x50FD); g.pc = 0x2FDE; return;
            }
            0x50FD => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5100 => {
                g.tick(12); g.set_hl(0x512C);
                g.tick(16); g.push16(0x5106); g.pc = 0x3C36; return;
            }
            0x5106 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5109 => {
                g.tick(12); g.set_hl(0x5120);
                g.tick(16); g.push16(0x510F); g.pc = 0x3C36; return;
            }
            0x510F => {
                g.tick(12); g.set_hl(0x5125);
                g.tick(12); g.set_de(0x5125);
                g.tick(16); g.push16(0x5118); g.pc = 0x32F0; return;
            }
            0x5118 => {
                g.tick(8); g.a = 0x07;
                g.tick(12); g.write8(0xD05B, g.a);
                g.tick(16);
                g.pc = 0x50C3;
                if g.should_yield() { return; }
                continue;
            }
            0x5146 => {
                g.tick(16); g.push16(0x5149); g.pc = 0x4F48; return;
            }
            0x5149 => {
                g.tick(12); g.a = g.read8(0xD799);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5162;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5150;
                if g.should_yield() { return; }
                continue;
            }
            0x5150 => {
                g.tick(12); g.set_hl(0x516B);
                g.tick(16); g.push16(0x5156); g.pc = 0x3C36; return;
            }
            0x5156 => {
                g.tick(12); g.set_hl(0x5170);
                g.tick(12); g.set_de(0x5170);
                g.tick(16); g.push16(0x515F); g.pc = 0x32F0; return;
            }
            0x515F => {
                g.tick(16);
                g.pc = 0x50C3;
                if g.should_yield() { return; }
                continue;
            }
            0x5162 => {
                g.tick(12); g.set_hl(0x5175);
                g.tick(16); g.push16(0x5168); g.pc = 0x3C36; return;
            }
            0x5168 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x517B => {
                g.tick(16); g.push16(0x517E); g.pc = 0x4F48; return;
            }
            0x517E => {
                g.tick(12); g.a = g.read8(0xD799);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51A8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5185;
                if g.should_yield() { return; }
                continue;
            }
            0x5185 => {
                g.tick(16); g.push16(0x5188); g.pc = 0x53F3; return;
            }
            0x5188 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5196;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x518A;
                if g.should_yield() { return; }
                continue;
            }
            0x518A => {
                g.tick(12); g.a = g.read8(0xD79B);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5196;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5191;
                if g.should_yield() { return; }
                continue;
            }
            0x5191 => {
                g.tick(8); g.e = 0x00;
                g.tick(16);
                g.pc = 0x53DE;
                return;
            }
            0x5196 => {
                g.tick(12); g.set_hl(0x51B1);
                g.tick(16); g.push16(0x519C); g.pc = 0x3C36; return;
            }
            0x519C => {
                g.tick(12); g.set_hl(0x51B6);
                g.tick(12); g.set_de(0x51B6);
                g.tick(16); g.push16(0x51A5); g.pc = 0x32F0; return;
            }
            0x51A5 => {
                g.tick(16);
                g.pc = 0x50C3;
                if g.should_yield() { return; }
                continue;
            }
            0x51A8 => {
                g.tick(12); g.set_hl(0x51BB);
                g.tick(16); g.push16(0x51AE); g.pc = 0x3C36; return;
            }
            0x51AE => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1d_51c1(g: &mut Gb) {
    loop {
        match g.pc {
            0x51C1 => {
                g.tick(16); g.push16(0x51C4); g.pc = 0x4F48; return;
            }
            0x51C4 => {
                g.tick(12); g.a = g.read8(0xD799);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51EE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51CB;
                if g.should_yield() { return; }
                continue;
            }
            0x51CB => {
                g.tick(16); g.push16(0x51CE); g.pc = 0x53F3; return;
            }
            0x51CE => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51DC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51D0;
                if g.should_yield() { return; }
                continue;
            }
            0x51D0 => {
                g.tick(12); g.a = g.read8(0xD79B);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51DC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51D7;
                if g.should_yield() { return; }
                continue;
            }
            0x51D7 => {
                g.tick(8); g.e = 0x01;
                g.tick(16);
                g.pc = 0x53DE;
                return;
            }
            0x51DC => {
                g.tick(12); g.set_hl(0x51F7);
                g.tick(16); g.push16(0x51E2); g.pc = 0x3C36; return;
            }
            0x51E2 => {
                g.tick(12); g.set_hl(0x51FC);
                g.tick(12); g.set_de(0x51FC);
                g.tick(16); g.push16(0x51EB); g.pc = 0x32F0; return;
            }
            0x51EB => {
                g.tick(16);
                g.pc = 0x50C3;
                return;
            }
            0x51EE => {
                g.tick(12); g.set_hl(0x5201);
                g.tick(16); g.push16(0x51F4); g.pc = 0x3C36; return;
            }
            0x51F4 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5207 => {
                g.tick(16); g.push16(0x520A); g.pc = 0x4F48; return;
            }
            0x520A => {
                g.tick(12); g.a = g.read8(0xD799);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5234;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5211;
                if g.should_yield() { return; }
                continue;
            }
            0x5211 => {
                g.tick(16); g.push16(0x5214); g.pc = 0x53F3; return;
            }
            0x5214 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5222;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5216;
                if g.should_yield() { return; }
                continue;
            }
            0x5216 => {
                g.tick(12); g.a = g.read8(0xD79B);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5222;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x521D;
                if g.should_yield() { return; }
                continue;
            }
            0x521D => {
                g.tick(8); g.e = 0x02;
                g.tick(16);
                g.pc = 0x53DE;
                return;
            }
            0x5222 => {
                g.tick(12); g.set_hl(0x523D);
                g.tick(16); g.push16(0x5228); g.pc = 0x3C36; return;
            }
            0x5228 => {
                g.tick(12); g.set_hl(0x5242);
                g.tick(12); g.set_de(0x5242);
                g.tick(16); g.push16(0x5231); g.pc = 0x32F0; return;
            }
            0x5231 => {
                g.tick(16);
                g.pc = 0x50C3;
                return;
            }
            0x5234 => {
                g.tick(12); g.set_hl(0x5247);
                g.tick(16); g.push16(0x523A); g.pc = 0x3C36; return;
            }
            0x523A => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x524D => {
                g.tick(16); g.push16(0x5250); g.pc = 0x4F48; return;
            }
            0x5250 => {
                g.tick(12); g.a = g.read8(0xD799);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x527A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5257;
                if g.should_yield() { return; }
                continue;
            }
            0x5257 => {
                g.tick(16); g.push16(0x525A); g.pc = 0x53F3; return;
            }
            0x525A => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5268;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x525C;
                if g.should_yield() { return; }
                continue;
            }
            0x525C => {
                g.tick(12); g.a = g.read8(0xD79B);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5268;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5263;
                if g.should_yield() { return; }
                continue;
            }
            0x5263 => {
                g.tick(8); g.e = 0x03;
                g.tick(16);
                g.pc = 0x53DE;
                return;
            }
            0x5268 => {
                g.tick(12); g.set_hl(0x5283);
                g.tick(16); g.push16(0x526E); g.pc = 0x3C36; return;
            }
            0x526E => {
                g.tick(12); g.set_hl(0x5288);
                g.tick(12); g.set_de(0x5288);
                g.tick(16); g.push16(0x5277); g.pc = 0x32F0; return;
            }
            0x5277 => {
                g.tick(16);
                g.pc = 0x50C3;
                return;
            }
            0x527A => {
                g.tick(12); g.set_hl(0x528D);
                g.tick(16); g.push16(0x5280); g.pc = 0x3C36; return;
            }
            0x5280 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5293 => {
                g.tick(16); g.push16(0x5296); g.pc = 0x4F48; return;
            }
            0x5296 => {
                g.tick(12); g.a = g.read8(0xD799);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52C0;
                    return;
                }
                g.tick(8);
                g.pc = 0x529D;
                if g.should_yield() { return; }
                continue;
            }
            0x529D => {
                g.tick(16); g.push16(0x52A0); g.pc = 0x53F3; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1d_52a0(g: &mut Gb) {
    loop {
        match g.pc {
            0x52A0 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52AE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52A2;
                if g.should_yield() { return; }
                continue;
            }
            0x52A2 => {
                g.tick(12); g.a = g.read8(0xD79B);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52AE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52A9;
                if g.should_yield() { return; }
                continue;
            }
            0x52A9 => {
                g.tick(8); g.e = 0x04;
                g.tick(16);
                g.pc = 0x53DE;
                if g.should_yield() { return; }
                continue;
            }
            0x52AE => {
                g.tick(12); g.set_hl(0x52C9);
                g.tick(16); g.push16(0x52B4); g.pc = 0x3C36; return;
            }
            0x52B4 => {
                g.tick(12); g.set_hl(0x52CE);
                g.tick(12); g.set_de(0x52CE);
                g.tick(16); g.push16(0x52BD); g.pc = 0x32F0; return;
            }
            0x52BD => {
                g.tick(16);
                g.pc = 0x50C3;
                return;
            }
            0x52C0 => {
                g.tick(12); g.set_hl(0x52D3);
                g.tick(16); g.push16(0x52C6); g.pc = 0x3C36; return;
            }
            0x52C6 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x52D9 => {
                g.tick(16); g.push16(0x52DC); g.pc = 0x4F48; return;
            }
            0x52DC => {
                g.tick(12); g.a = g.read8(0xD79A);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5306;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52E3;
                if g.should_yield() { return; }
                continue;
            }
            0x52E3 => {
                g.tick(16); g.push16(0x52E6); g.pc = 0x53F3; return;
            }
            0x52E6 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52F4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52E8;
                if g.should_yield() { return; }
                continue;
            }
            0x52E8 => {
                g.tick(12); g.a = g.read8(0xD79B);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52F4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52EF;
                if g.should_yield() { return; }
                continue;
            }
            0x52EF => {
                g.tick(8); g.e = 0x05;
                g.tick(16);
                g.pc = 0x53DE;
                if g.should_yield() { return; }
                continue;
            }
            0x52F4 => {
                g.tick(12); g.set_hl(0x530F);
                g.tick(16); g.push16(0x52FA); g.pc = 0x3C36; return;
            }
            0x52FA => {
                g.tick(12); g.set_hl(0x5314);
                g.tick(12); g.set_de(0x5314);
                g.tick(16); g.push16(0x5303); g.pc = 0x32F0; return;
            }
            0x5303 => {
                g.tick(16);
                g.pc = 0x50C3;
                return;
            }
            0x5306 => {
                g.tick(12); g.set_hl(0x5319);
                g.tick(16); g.push16(0x530C); g.pc = 0x3C36; return;
            }
            0x530C => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x531F => {
                g.tick(12); g.set_hl(0x6133);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x5327); g.pc = 0x3E84; return;
            }
            0x5327 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x53DE => {
                g.tick(12); g.set_hl(0x6150);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x53E6); g.pc = 0x3E84; return;
            }
            0x53E6 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x53E9 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD474);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x53F3 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD474);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5407 => {
                g.tick(16); g.push16(0x540A); g.pc = 0x3C29; return;
            }
            0x540A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x549C => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x54AB => {
                g.tick(8); g.a = 0x07;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(12);
                g.pc = 0x54B8;
                if g.should_yield() { return; }
                continue;
            }
            0x54B3 => {
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.pc = 0x54B8;
                if g.should_yield() { return; }
            }
            0x54B8 => {
                g.tick(8); g.a = 0x54;
                g.tick(16); g.push16(0x54BD); g.pc = 0x3EB4; return;
            }
            0x54BD => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5502 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x5510 => {
                g.tick(12); g.a = g.read8(0xD7A0);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x553A;
                    return;
                }
                g.tick(8);
                g.pc = 0x5517;
                if g.should_yield() { return; }
                continue;
            }
            0x5517 => {
                g.tick(12); g.set_hl(0x5543);
                g.tick(16); g.push16(0x551D); g.pc = 0x3C36; return;
            }
            0x551D => {
                g.tick(12); g.set_bc(0xEB01);
                g.tick(16); g.push16(0x5523); g.pc = 0x3E3F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1d_5523(g: &mut Gb) {
    loop {
        match g.pc {
            0x5523 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5532;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5525;
                if g.should_yield() { return; }
                continue;
            }
            0x5525 => {
                g.tick(12); g.set_hl(0x5548);
                g.tick(16); g.push16(0x552B); g.pc = 0x3C36; return;
            }
            0x552B => {
                g.tick(12); g.set_hl(0xD7A0);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x5540;
                if g.should_yield() { return; }
                continue;
            }
            0x5532 => {
                g.tick(12); g.set_hl(0x5553);
                g.tick(16); g.push16(0x5538); g.pc = 0x3C36; return;
            }
            0x5538 => {
                g.tick(12);
                g.pc = 0x5540;
                if g.should_yield() { return; }
                continue;
            }
            0x553A => {
                g.tick(12); g.set_hl(0x554E);
                g.tick(16); g.push16(0x5540); g.pc = 0x3C36; return;
            }
            0x5540 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x55AC => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x55B3 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD37, g.a);
                g.tick(12); g.set_de(0xCC5B);
                g.tick(12); g.set_hl(0x55E3);
                g.pc = 0x55BD;
                if g.should_yield() { return; }
            }
            0x55BD => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55DF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55C1;
                if g.should_yield() { return; }
                continue;
            }
            0x55C1 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0x1C;
                g.tick(16); g.push16(0x55CC); g.pc = 0x3EB4; return;
            }
            0x55CC => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55BD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55D2;
                if g.should_yield() { return; }
                continue;
            }
            0x55D2 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCD37);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x55BD;
                if g.should_yield() { return; }
                continue;
            }
            0x55DF => {
                g.tick(8); g.a = 0xFF;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x55E8 => {
                g.tick(12); g.a = g.read8(0xD7A2);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5611;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55EF;
                if g.should_yield() { return; }
                continue;
            }
            0x55EF => {
                g.tick(12); g.set_hl(0x5641);
                g.tick(16); g.push16(0x55F5); g.pc = 0x3C36; return;
            }
            0x55F5 => {
                g.tick(16); g.push16(0x55F8); g.pc = 0x55B3; return;
            }
            0x55F8 => {
                g.tick(12); g.a = g.read8(0xCD37);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5608;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55FE;
                if g.should_yield() { return; }
                continue;
            }
            0x55FE => {
                g.tick(8); g.b = 0x18;
                g.tick(12); g.set_hl(0x4FF2);
                g.tick(16); g.push16(0x5606); g.pc = 0x3E84; return;
            }
            0x5606 => {
                g.tick(12);
                g.pc = 0x560E;
                if g.should_yield() { return; }
                continue;
            }
            0x5608 => {
                g.tick(12); g.set_hl(0x5646);
                g.tick(16); g.push16(0x560E); g.pc = 0x3C36; return;
            }
            0x560E => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5611 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x561D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5615;
                if g.should_yield() { return; }
                continue;
            }
            0x5615 => {
                g.tick(12); g.set_hl(0x564B);
                g.tick(16); g.push16(0x561B); g.pc = 0x3C36; return;
            }
            0x561B => {
                g.tick(12);
                g.pc = 0x560E;
                if g.should_yield() { return; }
                continue;
            }
            0x561D => {
                g.tick(16); g.push16(0x5620); g.pc = 0x5663; return;
            }
            0x5620 => {
                g.tick(12); g.set_hl(0x5650);
                g.tick(16); g.push16(0x5626); g.pc = 0x3C36; return;
            }
            0x5626 => {
                g.tick(12); g.set_hl(0xD7A2);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD70F);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.c = 0x1E;
                g.tick(16); g.push16(0x5634); g.pc = 0x3E59; return;
            }
            0x5634 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x560E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5636;
                if g.should_yield() { return; }
                continue;
            }
            0x5636 => {
                g.tick(12); g.set_hl(0xD7A2);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFB; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x560E;
                if g.should_yield() { return; }
                continue;
            }
            0x5656 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(8); g.a = 0x54;
                g.tick(16); g.push16(0x5660); g.pc = 0x3EB4; return;
            }
            0x5660 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5663 => {
                g.tick(8); g.b = 0x18;
                g.tick(12); g.set_hl(0x50D7);
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x56A7 => {
                g.tick(16); g.push16(0x56AA); g.pc = 0x2156; return;
            }
            0x56AA => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x56C4 => {
                g.tick(12); g.set_hl(0x4F12);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x56CC); g.pc = 0x3E84; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1d_56cc(g: &mut Gb) {
    loop {
        match g.pc {
            0x56CC => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x570D => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x5752 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x576A => {
                g.tick(8); g.a = 0x28;
                g.tick(16); g.push16(0x576F); g.pc = 0x118B; return;
            }
            0x576F => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x577E => {
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(8); g.b = 0x06;
                g.tick(8); g.push16(0x5786); g.pc = 0x0038; return;
            }
            0x5786 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5787;
                if g.should_yield() { return; }
                continue;
            }
            0x5787 => {
                g.tick(12); g.set_bc(0x080A);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.push16(0x578C); g.pc = 0x0038; return;
            }
            0x5789 => {
                g.tick(12); g.write8(0xFF09, (g.sp & 0xFF) as u8); g.write8(0xFF0A, (g.sp >> 8) as u8);
                g.pc = 0x578C;
                if g.should_yield() { return; }
            }
            0x578C => {
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x4402;
                    return;
                }
                g.tick(12);
                g.pc = 0x578F;
                if g.should_yield() { return; }
                continue;
            }
            0x578F => {
                g.tick(12); g.write8(0xFF05, (g.sp & 0xFF) as u8); g.write8(0xFF06, (g.sp >> 8) as u8);
                g.tick(8); g.push16(0x5793); g.pc = 0x0038; return;
            }
            0x5793 => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.push16(0x5796); g.pc = 0x0000; return;
            }
            0x5796 => {
                g.tick(4); g.op_rlca();
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.push16(0x579A); g.pc = 0x0000; return;
            }
            0x579A => {
                g.tick(4); g.op_rlca();
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(8); g.alu_or(0xC6);
                g.tick(12); g.set_bc(0x0707);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.push16(0x57A4); g.pc = 0x0018; return;
            }
            0x57A4 => {
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4); let v_t = g.h; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.pc = 0x57AC;
                if g.should_yield() { return; }
            }
            0x57AC => {
                g.tick(16); g.push16(0x57AF); g.pc = 0x3C29; return;
            }
            0x57AF => {
                g.tick(12); g.set_hl(0x57C1);
                g.tick(12); g.a = g.read8(0xD64B);
                g.tick(16); g.push16(0x57B8); g.pc = 0x3D93; return;
            }
            0x57B8 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x57B9 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xD64B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x57D7 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x57D8 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(12); g.set_de(0x57F3);
                g.tick(16); g.push16(0x57E6); g.pc = 0x3509; return;
            }
            0x57E6 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(16); g.push16(0x57ED); g.pc = 0x3415; return;
            }
            0x57ED => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD64B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x57FA => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x57FF;
                if g.should_yield() { return; }
                continue;
            }
            0x57FF => {
                g.tick(16); g.push16(0x5802); g.pc = 0x3DDB; return;
            }
            0x5802 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.set_hl(0xD354);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x5812); g.pc = 0x2817; return;
            }
            0x5812 => {
                g.tick(16); g.push16(0x5815); g.pc = 0x3DDB; return;
            }
            0x5815 => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5979);
                g.tick(12); g.set_de(0x597E);
                g.tick(16); g.push16(0x5825); g.pc = 0x32F0; return;
            }
            0x5825 => {
                g.tick(8); g.a = 0xF3;
                g.tick(12); g.write8(0xD058, g.a);
                g.tick(12); g.a = g.read8(0xD714);
                g.tick(8); g.alu_add(0x00);
                g.tick(12); g.write8(0xD05C, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD64B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x583B => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x57B9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5843;
                if g.should_yield() { return; }
                continue;
            }
            0x5843 => {
                g.tick(16); g.push16(0x5846); g.pc = 0x231C; return;
            }
            0x5846 => {
                g.tick(12); g.set_hl(0xD866);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xF0;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x5857); g.pc = 0x5948; return;
            }
            0x5857 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x585E); g.pc = 0x353E; return;
            }
            0x585E => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD64B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5864 => {
                g.tick(8); g.b = 0x02;
                g.tick(12); g.set_hl(0x59F4);
                g.tick(16); g.push16(0x586C); g.pc = 0x3E84; return;
            }
            0x586C => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x5873); g.pc = 0x5948; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1d_5873(g: &mut Gb) {
    loop {
        match g.pc {
            0x5873 => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x587A); g.pc = 0x353E; return;
            }
            0x587A => {
                g.tick(12); g.set_de(0x5894);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x5884); g.pc = 0x363D; return;
            }
            0x5884 => {
                g.tick(8); g.a = 0xDE;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x15;
                g.tick(16); g.push16(0x588E); g.pc = 0x3EB4; return;
            }
            0x588E => {
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xD64B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x589A => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x58A0;
                if g.should_yield() { return; }
                continue;
            }
            0x58A0 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x58B0); g.pc = 0x3488; return;
            }
            0x58B0 => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x58BA); g.pc = 0x3488; return;
            }
            0x58BA => {
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x58C1); g.pc = 0x5948; return;
            }
            0x58C1 => {
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xD64B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58C7 => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.a = 0x0C;
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x58D2); g.pc = 0x3488; return;
            }
            0x58D2 => {
                g.tick(8); g.a = 0x04;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x58D9); g.pc = 0x5948; return;
            }
            0x58D9 => {
                g.tick(8); g.a = 0x07;
                g.tick(12); g.write8(0xD64B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58DF => {
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x58E9); g.pc = 0x3488; return;
            }
            0x58E9 => {
                g.tick(8); g.a = 0x05;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x58F0); g.pc = 0x5948; return;
            }
            0x58F0 => {
                g.tick(12); g.set_de(0x5900);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x58FA); g.pc = 0x363D; return;
            }
            0x58FA => {
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xD64B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5903 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5909;
                if g.should_yield() { return; }
                continue;
            }
            0x5909 => {
                g.tick(8); g.a = 0xDE;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x5913); g.pc = 0x3EB4; return;
            }
            0x5913 => {
                g.tick(8); g.a = 0x09;
                g.tick(12); g.write8(0xD64B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5919 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(12); g.set_de(0x5934);
                g.tick(16); g.push16(0x5927); g.pc = 0x3509; return;
            }
            0x5927 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(16); g.push16(0x592E); g.pc = 0x3415; return;
            }
            0x592E => {
                g.tick(8); g.a = 0x0A;
                g.tick(12); g.write8(0xD64B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5939 => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x593E;
                if g.should_yield() { return; }
                continue;
            }
            0x593E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD64B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5948 => {
                g.tick(8); g.a = 0xF0;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(16); g.push16(0x5950); g.pc = 0x2817; return;
            }
            0x5950 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5961 => {
                g.tick(12); g.a = g.read8(0xD866);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                g.tick(12); g.set_hl(0x5974);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x596E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x596B;
                if g.should_yield() { return; }
                continue;
            }
            0x596B => {
                g.tick(12); g.set_hl(0x5983);
                g.pc = 0x596E;
                if g.should_yield() { return; }
            }
            0x596E => {
                g.tick(16); g.push16(0x5971); g.pc = 0x3C36; return;
            }
            0x5971 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x598E => {
                g.tick(12); g.a = g.read8(0xD716);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x5997); g.pc = 0x2E93; return;
            }
            0x5997 => {
                g.tick(12); g.set_hl(0x59A0);
                g.tick(16); g.push16(0x599D); g.pc = 0x3C36; return;
            }
            0x599D => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x59FB => {
                g.tick(16); g.push16(0x59FE); g.pc = 0x5A11; return;
            }
            0x59FE => {
                g.tick(16); g.push16(0x5A01); g.pc = 0x3C29; return;
            }
            0x5A01 => {
                g.tick(12); g.set_hl(0x5AD5);
                g.tick(12); g.set_de(0x5A3B);
                g.tick(12); g.a = g.read8(0xD64C);
                g.tick(16); g.push16(0x5A0D); g.pc = 0x30FC; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1d_5a0d(g: &mut Gb) {
    loop {
        match g.pc {
            0x5A0D => {
                g.tick(12); g.write8(0xD64C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A11 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5A19;
                if g.should_yield() { return; }
                continue;
            }
            0x5A19 => {
                g.tick(12); g.set_hl(0xD733);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD862);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A29;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5A25;
                if g.should_yield() { return; }
                continue;
            }
            0x5A25 => {
                g.tick(8); g.a = 0x05;
                g.tick(12);
                g.pc = 0x5A2B;
                if g.should_yield() { return; }
                continue;
            }
            0x5A29 => {
                g.tick(8); g.a = 0x24;
                g.pc = 0x5A2B;
                if g.should_yield() { return; }
            }
            0x5A2B => {
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0002);
                g.tick(8); g.a = 0x17;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x5AE3 => {
                g.tick(12); g.set_hl(0x5AD5);
                g.tick(16); g.push16(0x5AE9); g.pc = 0x3168; return;
            }
            0x5AE9 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5B56 => {
                g.tick(16); g.push16(0x5B59); g.pc = 0x5B6C; return;
            }
            0x5B59 => {
                g.tick(16); g.push16(0x5B5C); g.pc = 0x3C29; return;
            }
            0x5B5C => {
                g.tick(12); g.set_hl(0x5C2C);
                g.tick(12); g.set_de(0x5B92);
                g.tick(12); g.a = g.read8(0xD64D);
                g.tick(16); g.push16(0x5B68); g.pc = 0x30FC; return;
            }
            0x5B68 => {
                g.tick(12); g.write8(0xD64D, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B6C => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5B74;
                if g.should_yield() { return; }
                continue;
            }
            0x5B74 => {
                g.tick(12); g.a = g.read8(0xD863);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B80;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B7B;
                if g.should_yield() { return; }
                continue;
            }
            0x5B7B => {
                g.tick(8); g.a = 0x05;
                g.tick(16);
                g.pc = 0x5B82;
                if g.should_yield() { return; }
                continue;
            }
            0x5B80 => {
                g.tick(8); g.a = 0x24;
                g.pc = 0x5B82;
                if g.should_yield() { return; }
            }
            0x5B82 => {
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0002);
                g.tick(8); g.a = 0x17;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x5C3A => {
                g.tick(12); g.set_hl(0x5C2C);
                g.tick(16); g.push16(0x5C40); g.pc = 0x3168; return;
            }
            0x5C40 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5CAD => {
                g.tick(16); g.push16(0x5CB0); g.pc = 0x5CC3; return;
            }
            0x5CB0 => {
                g.tick(16); g.push16(0x5CB3); g.pc = 0x3C29; return;
            }
            0x5CB3 => {
                g.tick(12); g.set_hl(0x5D89);
                g.tick(12); g.set_de(0x5CE9);
                g.tick(12); g.a = g.read8(0xD64E);
                g.tick(16); g.push16(0x5CBF); g.pc = 0x30FC; return;
            }
            0x5CBF => {
                g.tick(12); g.write8(0xD64E, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5CC3 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5CCB;
                if g.should_yield() { return; }
                continue;
            }
            0x5CCB => {
                g.tick(12); g.a = g.read8(0xD864);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5CD7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5CD2;
                if g.should_yield() { return; }
                continue;
            }
            0x5CD2 => {
                g.tick(8); g.a = 0x0E;
                g.tick(16);
                g.pc = 0x5CD9;
                if g.should_yield() { return; }
                continue;
            }
            0x5CD7 => {
                g.tick(8); g.a = 0x3B;
                g.pc = 0x5CD9;
                if g.should_yield() { return; }
            }
            0x5CD9 => {
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0002);
                g.tick(8); g.a = 0x17;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x5D97 => {
                g.tick(12); g.set_hl(0x5D89);
                g.tick(16); g.push16(0x5D9D); g.pc = 0x3168; return;
            }
            0x5D9D => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5F07 => {
                g.tick(12); g.set_de(0xFFE0);
                g.tick(16); g.push16(0x5F0D); g.pc = 0x5F52; return;
            }
            0x5F0D => {
                g.tick(12); g.set_de(0x0240);
                g.tick(16); g.push16(0x5F13); g.pc = 0x5F52; return;
            }
            0x5F13 => {
                g.tick(16); g.push16(0x5F16); g.pc = 0x3DDB; return;
            }
            0x5F16 => {
                g.tick(16); g.push16(0x5F19); g.pc = 0x2233; return;
            }
            0x5F19 => {
                g.tick(8); g.a = g.read8(0xFFAF);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.e = 0x01;
                g.tick(8); g.b = 0x64;
                g.pc = 0x5F20;
                if g.should_yield() { return; }
            }
            0x5F20 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.alu_xor(0xFE);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(8); g.write8(0xFFAF, g.a);
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0xB4;
                g.tick(16); g.push16(0x5F2F); g.pc = 0x2211; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1d_5f2f(g: &mut Gb) {
    loop {
        match g.pc {
            0x5F2F => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x5F35); g.pc = 0x372F; return;
            }
            0x5F35 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5F20;
                    return;
                }
                g.tick(8);
                g.pc = 0x5F38;
                if g.should_yield() { return; }
                continue;
            }
            0x5F38 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.write8(0xFFAF, g.a);
                g.tick(16); g.push16(0x5F3E); g.pc = 0x2233; return;
            }
            0x5F3E => {
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0xB9;
                g.tick(16); g.push16(0x5F45); g.pc = 0x2211; return;
            }
            0x5F45 => {
                g.tick(12); g.a = g.read8(0xC02A);
                g.tick(8); g.alu_cp(0xB9);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5F45;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F4C;
                if g.should_yield() { return; }
                continue;
            }
            0x5F4C => {
                g.tick(16); g.push16(0x5F4F); g.pc = 0x231C; return;
            }
            0x5F4F => {
                g.tick(16);
                g.pc = 0x216B;
                return;
            }
            0x5F52 => {
                g.tick(12); g.set_hl(0xD526);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_or(0x98);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5F6C); g.pc = 0x0B95; return;
            }
            0x5F6C => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x3DDB;
                return;
            }
            0x5F74 => {
                g.tick(12); g.set_hl(0x5FAA);
                g.tick(16); g.push16(0x5F7A); g.pc = 0x6153; return;
            }
            0x5F7A => {
                g.tick(12); g.write8(0xCD41, g.a);
                g.tick(12); g.set_hl(0xD6EF);
                g.tick(12); g.a = g.read8(0xCD41);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x02;
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x5F8B); g.pc = 0x3EB4; return;
            }
            0x5F8B => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5FA5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F8F;
                if g.should_yield() { return; }
                continue;
            }
            0x5F8F => {
                g.tick(16); g.push16(0x5F92); g.pc = 0x3C29; return;
            }
            0x5F92 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x5FA0); g.pc = 0x2EC4; return;
            }
            0x5FA0 => {
                g.tick(8); g.a = 0x26;
                g.tick(16);
                g.pc = 0x3F3A;
                return;
            }
            0x5FA5 => {
                g.tick(8); g.a = 0xFF;
                g.tick(8); g.write8(0xFFEB, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x608E => {
                g.tick(8); g.b = 0x45;
                g.tick(8); g.a = 0x1C;
                g.tick(16); g.push16(0x6095); g.pc = 0x3EB4; return;
            }
            0x6095 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60CE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6099;
                if g.should_yield() { return; }
                continue;
            }
            0x6099 => {
                g.tick(12); g.set_hl(0x611E);
                g.tick(16); g.push16(0x609F); g.pc = 0x6153; return;
            }
            0x609F => {
                g.tick(12); g.write8(0xCD41, g.a);
                g.tick(12); g.set_hl(0xD6FD);
                g.tick(12); g.a = g.read8(0xCD41);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x02;
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x60B0); g.pc = 0x3EB4; return;
            }
            0x60B0 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60CE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60B4;
                if g.should_yield() { return; }
                continue;
            }
            0x60B4 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF9F, g.a);
                g.tick(8); g.write8(0xFFA0, g.a);
                g.tick(8); g.write8(0xFFA1, g.a);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_sub(0x3B);
                g.tick(8); g.alu_cp(0x0A);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60D3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60C4;
                if g.should_yield() { return; }
                continue;
            }
            0x60C4 => {
                g.tick(8); g.alu_cp(0x14);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60D9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60C8;
                if g.should_yield() { return; }
                continue;
            }
            0x60C8 => {
                g.tick(8); g.alu_cp(0x28);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x60D9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x60CC;
                if g.should_yield() { return; }
                continue;
            }
            0x60CC => {
                g.tick(12);
                g.pc = 0x60E5;
                if g.should_yield() { return; }
                continue;
            }
            0x60CE => {
                g.tick(8); g.a = 0xFF;
                g.tick(8); g.write8(0xFFEB, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x60D3 => {
                g.tick(8); g.a = 0x10;
                g.tick(8); g.write8(0xFFA1, g.a);
                g.tick(12);
                g.pc = 0x60E9;
                if g.should_yield() { return; }
                continue;
            }
            0x60D9 => {
                g.tick(8); g.a = 0x20;
                g.tick(8); g.write8(0xFFA1, g.a);
                g.tick(12);
                g.pc = 0x60E9;
                if g.should_yield() { return; }
                continue;
            }
            0x60E5 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFA0, g.a);
                g.pc = 0x60E9;
                if g.should_yield() { return; }
            }
            0x60E9 => {
                g.tick(12); g.set_de(0xD5A4);
                g.tick(12); g.set_hl(0xFFA1);
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0x0B;
                g.tick(16); g.push16(0x60F6); g.pc = 0x3EB4; return;
            }
            0x60F6 => {
                g.tick(12); g.set_hl(0xD6FD);
                g.tick(12); g.a = g.read8(0xCD41);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x6104); g.pc = 0x3EB4; return;
            }
            0x6104 => {
                g.tick(16); g.push16(0x6107); g.pc = 0x3C29; return;
            }
            0x6107 => {
                g.tick(12); g.a = g.read8(0xD5A3);
                g.tick(8); g.alu_cp(0x99);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6119;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x610E;
                if g.should_yield() { return; }
                continue;
            }
            0x610E => {
                g.tick(12); g.a = g.read8(0xD5A4);
                g.tick(8); g.alu_cp(0x99);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6119;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6115;
                if g.should_yield() { return; }
                continue;
            }
            0x6115 => {
                g.tick(8); g.a = 0x2E;
                g.tick(12);
                g.pc = 0x611B;
                return;
            }
            0x6119 => {
                g.tick(8); g.a = 0x2D;
                g.pc = 0x611B;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

