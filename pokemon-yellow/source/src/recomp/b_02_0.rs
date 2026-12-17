// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x02 (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_02_5064(g: &mut Gb) {
    loop {
        match g.pc {
            0x5064 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFC6, g.a);
                g.tick(12); g.write8(0xD082, g.a);
                g.tick(16); g.push16(0x506E); g.pc = 0x2233; return;
            }
            0x506E => {
                g.tick(16); g.push16(0x5071); g.pc = 0x1E64; return;
            }
            0x5071 => {
                g.tick(8); g.c = 0x08;
                g.tick(12); g.a = g.read8(0xD05B);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x507D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5079;
                if g.should_yield() { return; }
                continue;
            }
            0x5079 => {
                g.tick(8); g.a = 0xEA;
                g.tick(12);
                g.pc = 0x509A;
                if g.should_yield() { return; }
                continue;
            }
            0x507D => {
                g.tick(12); g.a = g.read8(0xD058);
                g.tick(8); g.alu_cp(0xC8);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5098;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5084;
                if g.should_yield() { return; }
                continue;
            }
            0x5084 => {
                g.tick(8); g.alu_cp(0xF3);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5094;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5088;
                if g.should_yield() { return; }
                continue;
            }
            0x5088 => {
                g.tick(8); g.alu_cp(0xF7);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5090;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x508C;
                if g.should_yield() { return; }
                continue;
            }
            0x508C => {
                g.tick(8); g.a = 0xEA;
                g.tick(12);
                g.pc = 0x509A;
                if g.should_yield() { return; }
                continue;
            }
            0x5090 => {
                g.tick(8); g.a = 0xED;
                g.tick(12);
                g.pc = 0x509A;
                if g.should_yield() { return; }
                continue;
            }
            0x5094 => {
                g.tick(8); g.a = 0xF3;
                g.tick(12);
                g.pc = 0x509A;
                if g.should_yield() { return; }
                continue;
            }
            0x5098 => {
                g.tick(8); g.a = 0xF0;
                g.pc = 0x509A;
                if g.should_yield() { return; }
            }
            0x509A => {
                g.tick(16);
                g.pc = 0x2211;
                return;
            }
            0x509D => {
                g.tick(8); g.c = 0x00;
                g.pc = 0x509F;
                if g.should_yield() { return; }
            }
            0x509F => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC026);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50CB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50A9;
                if g.should_yield() { return; }
                continue;
            }
            0x50A9 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x50C8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50AE;
                if g.should_yield() { return; }
                continue;
            }
            0x50AE => {
                g.tick(12); g.a = g.read8(0xC002);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50C8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50B4;
                if g.should_yield() { return; }
                continue;
            }
            0x50B4 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50CB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50B8;
                if g.should_yield() { return; }
                continue;
            }
            0x50B8 => {
                g.tick(8);
                g.a = g.a | 0x80;
                g.tick(12); g.write8(0xC002, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF25, g.a);
                g.tick(8); g.write8(0xFF1A, g.a);
                g.tick(8); g.a = 0x80;
                g.tick(8); g.write8(0xFF1A, g.a);
                g.tick(12);
                g.pc = 0x50CB;
                if g.should_yield() { return; }
                continue;
            }
            0x50C8 => {
                g.tick(16); g.push16(0x50CB); g.pc = 0x50D2; return;
            }
            0x50CB => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(8); g.alu_cp(0x07);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x509F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50D1;
                if g.should_yield() { return; }
                continue;
            }
            0x50D1 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x50D2 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC0B6);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x516A;
                    return;
                }
                g.tick(12);
                g.pc = 0x50DE;
                if g.should_yield() { return; }
                continue;
            }
            0x50DE => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x50EE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50E5;
                if g.should_yield() { return; }
                continue;
            }
            0x50E5 => {
                g.tick(12); g.set_hl(0xC02A);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50EE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50ED;
                if g.should_yield() { return; }
                continue;
            }
            0x50ED => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x50EE => {
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50F9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50F6;
                if g.should_yield() { return; }
                continue;
            }
            0x50F6 => {
                g.tick(16); g.push16(0x50F9); g.pc = 0x57F4; return;
            }
            0x50F9 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC036);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x510B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5103;
                if g.should_yield() { return; }
                continue;
            }
            0x5103 => {
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x511F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x510B;
                if g.should_yield() { return; }
                continue;
            }
            0x510B => {
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(4, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5116;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5113;
                if g.should_yield() { return; }
                continue;
            }
            0x5113 => {
                g.tick(16);
                g.pc = 0x56E0;
                return;
            }
            0x5116 => {
                g.tick(12); g.set_hl(0xC04E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5120;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x511E;
                if g.should_yield() { return; }
                continue;
            }
            0x511E => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.pc = 0x511F;
                if g.should_yield() { return; }
            }
            0x511F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5120 => {
                g.tick(12); g.set_hl(0xC056);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5129;
                    return;
                }
                g.tick(8);
                g.pc = 0x5128;
                if g.should_yield() { return; }
                continue;
            }
            0x5128 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_02_5129(g: &mut Gb) {
    loop {
        match g.pc {
            0x5129 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_hl(0xC05E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5136;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5134;
                if g.should_yield() { return; }
                continue;
            }
            0x5134 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5136 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_t = g.read8(g.hl()); let v_r = g.cb_swap(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC066);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(3, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5156;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5148;
                if g.should_yield() { return; }
                continue;
            }
            0x5148 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xF7; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5154;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5152;
                if g.should_yield() { return; }
                continue;
            }
            0x5152 => {
                g.tick(8); g.a = 0x00;
                g.pc = 0x5154;
                if g.should_yield() { return; }
            }
            0x5154 => {
                g.tick(12);
                g.pc = 0x5162;
                if g.should_yield() { return; }
                continue;
            }
            0x5156 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_and(0xF0);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5162;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5160;
                if g.should_yield() { return; }
                continue;
            }
            0x5160 => {
                g.tick(8); g.a = 0xFF;
                g.pc = 0x5162;
                if g.should_yield() { return; }
            }
            0x5162 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.b = 0x03;
                g.tick(16); g.push16(0x5168); g.pc = 0x5810; return;
            }
            0x5168 => {
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x516A => {
                g.tick(12); g.set_hl(0xC06E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.set_hl(0xC04E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xEF; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x518C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5181;
                if g.should_yield() { return; }
                continue;
            }
            0x5181 => {
                g.tick(12); g.a = g.read8(0xD082);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x518C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5188;
                if g.should_yield() { return; }
                continue;
            }
            0x5188 => {
                g.tick(16); g.push16(0x518B); g.pc = 0x55A3; return;
            }
            0x518B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x518C => {
                g.tick(16); g.push16(0x518F); g.pc = 0x5190; return;
            }
            0x518F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5190 => {
                g.tick(16); g.push16(0x5193); g.pc = 0x580C; return;
            }
            0x5193 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x521E;
                    return;
                }
                g.tick(12);
                g.pc = 0x5199;
                if g.should_yield() { return; }
                continue;
            }
            0x5199 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51CE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51A3;
                if g.should_yield() { return; }
                continue;
            }
            0x51A3 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x51AA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51A8;
                if g.should_yield() { return; }
                continue;
            }
            0x51A8 => {
                g.tick(12);
                g.pc = 0x51E9;
                if g.should_yield() { return; }
                continue;
            }
            0x51AA => {
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFB; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC036);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_cp(0x06);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51BE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51B6;
                if g.should_yield() { return; }
                continue;
            }
            0x51B6 => {
                g.tick(8); g.a = 0x00;
                g.tick(8); g.write8(0xFF1A, g.a);
                g.tick(8); g.a = 0x80;
                g.tick(8); g.write8(0xFF1A, g.a);
                g.pc = 0x51BE;
                if g.should_yield() { return; }
            }
            0x51BE => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51CC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51C0;
                if g.should_yield() { return; }
                continue;
            }
            0x51C0 => {
                g.tick(12); g.a = g.read8(0xC003);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x51CC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51C6;
                if g.should_yield() { return; }
                continue;
            }
            0x51C6 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC003, g.a);
                g.tick(12);
                g.pc = 0x51E9;
                if g.should_yield() { return; }
                continue;
            }
            0x51CC => {
                g.tick(12);
                g.pc = 0x51F2;
                if g.should_yield() { return; }
                continue;
            }
            0x51CE => {
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0xC006);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xC016);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x5190;
                if g.should_yield() { return; }
                continue;
            }
            0x51E9 => {
                g.tick(12); g.set_hl(0x596A);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.a = g.read8(0xFF25);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_and(v_t);
                g.tick(8); g.write8(0xFF25, g.a);
                g.pc = 0x51F2;
                if g.should_yield() { return; }
            }
            0x51F2 => {
                g.tick(12); g.a = g.read8(0xC02A);
                g.tick(8); g.alu_cp(0x14);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x51FB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x51F9;
                if g.should_yield() { return; }
                continue;
            }
            0x51F9 => {
                g.tick(12);
                g.pc = 0x5218;
                return;
            }
            0x51FB => {
                g.tick(12); g.a = g.read8(0xC02A);
                g.tick(8); g.alu_cp(0x86);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5218;
                    return;
                }
                g.tick(8);
                g.pc = 0x5202;
                if g.should_yield() { return; }
                continue;
            }
            0x5202 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5206;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5204;
                if g.should_yield() { return; }
                continue;
            }
            0x5204 => {
                g.tick(12);
                g.pc = 0x5218;
                return;
            }
            0x5206 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x520F;
                    return;
                }
                g.tick(8);
                g.pc = 0x520B;
                if g.should_yield() { return; }
                continue;
            }
            0x520B => {
                g.tick(16); g.push16(0x520E); g.pc = 0x5692; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_02_520e(g: &mut Gb) {
    loop {
        match g.pc {
            0x520E => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x520F;
                if g.should_yield() { return; }
                continue;
            }
            0x520F => {
                g.tick(12); g.a = g.read8(0xC005);
                g.tick(8); g.write8(0xFF24, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC005, g.a);
                g.pc = 0x5218;
                if g.should_yield() { return; }
            }
            0x5218 => {
                g.tick(12); g.set_hl(0xC026);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x521E => {
                g.tick(8); g.alu_cp(0xFD);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5253;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5223;
                if g.should_yield() { return; }
                continue;
            }
            0x5223 => {
                g.tick(16); g.push16(0x5226); g.pc = 0x580C; return;
            }
            0x5226 => {
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x522A); g.pc = 0x580C; return;
            }
            0x522A => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(g.de());
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0xC006);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xC016);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x5190;
                return;
            }
            0x5253 => {
                g.tick(8); g.alu_cp(0xFE);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x528E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5258;
                if g.should_yield() { return; }
                continue;
            }
            0x5258 => {
                g.tick(16); g.push16(0x525B); g.pc = 0x580C; return;
            }
            0x525B => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5277;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x525F;
                if g.should_yield() { return; }
                continue;
            }
            0x525F => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC0BE);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5275;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5269;
                if g.should_yield() { return; }
                continue;
            }
            0x5269 => {
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x526F); g.pc = 0x580C; return;
            }
            0x526F => {
                g.tick(16); g.push16(0x5272); g.pc = 0x580C; return;
            }
            0x5272 => {
                g.tick(16);
                g.pc = 0x5190;
                return;
            }
            0x5275 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x5277;
                if g.should_yield() { return; }
            }
            0x5277 => {
                g.tick(16); g.push16(0x527A); g.pc = 0x580C; return;
            }
            0x527A => {
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x527E); g.pc = 0x580C; return;
            }
            0x527E => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0xC006);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x5190;
                return;
            }
            0x528E => {
                g.tick(8); g.alu_and(0xF0);
                g.tick(8); g.alu_cp(0xD0);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x52CD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5295;
                if g.should_yield() { return; }
                continue;
            }
            0x5295 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC0C6);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52CA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52A4;
                if g.should_yield() { return; }
                continue;
            }
            0x52A4 => {
                g.tick(16); g.push16(0x52A7); g.pc = 0x580C; return;
            }
            0x52A7 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52B6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52AD;
                if g.should_yield() { return; }
                continue;
            }
            0x52AD => {
                g.tick(8); g.alu_cp(0x06);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52C3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52B1;
                if g.should_yield() { return; }
                continue;
            }
            0x52B1 => {
                g.tick(12); g.set_hl(0xC0E7);
                g.tick(12);
                g.pc = 0x52B9;
                if g.should_yield() { return; }
                continue;
            }
            0x52B6 => {
                g.tick(12); g.set_hl(0xC0E6);
                g.pc = 0x52B9;
                if g.should_yield() { return; }
            }
            0x52B9 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_and(0x30);
                g.tick(8);
                let v_r = g.cb_sla(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.pc = 0x52C3;
                if g.should_yield() { return; }
            }
            0x52C3 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC0DE);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.pc = 0x52CA;
                if g.should_yield() { return; }
            }
            0x52CA => {
                g.tick(16);
                g.pc = 0x5190;
                return;
            }
            0x52CD => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_cp(0xE8);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x52DF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52D2;
                if g.should_yield() { return; }
                continue;
            }
            0x52D2 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_xor(0x01);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x5190;
                return;
            }
            0x52DF => {
                g.tick(8); g.alu_cp(0xEA);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5317;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x52E3;
                if g.should_yield() { return; }
                continue;
            }
            0x52E3 => {
                g.tick(16); g.push16(0x52E6); g.pc = 0x580C; return;
            }
            0x52E6 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC04E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC06E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x52F5); g.pc = 0x580C; return;
            }
            0x52F5 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.alu_and(0xF0);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC056);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.e; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_hl(0xC05E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x5190;
                return;
            }
            0x5317 => {
                g.tick(8); g.alu_cp(0xEB);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x534F;
                    return;
                }
                g.tick(8);
                g.pc = 0x531B;
                if g.should_yield() { return; }
                continue;
            }
            0x531B => {
                g.tick(16); g.push16(0x531E); g.pc = 0x580C; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_02_531e(g: &mut Gb) {
    loop {
        match g.pc {
            0x531E => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC076);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5328); g.pc = 0x580C; return;
            }
            0x5328 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.alu_and(0xF0);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(16); g.push16(0x5334); g.pc = 0x5830; return;
            }
            0x5334 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC0A6);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC0AE);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x10; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x534B); g.pc = 0x580C; return;
            }
            0x534B => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(16);
                g.pc = 0x54B5;
                return;
            }
            0x534F => {
                g.tick(8); g.alu_cp(0xEC);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5364;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5353;
                if g.should_yield() { return; }
                continue;
            }
            0x5353 => {
                g.tick(16); g.push16(0x5356); g.pc = 0x580C; return;
            }
            0x5356 => {
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rrca();
                g.tick(8); g.alu_and(0xC0);
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC03E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x5190;
                return;
            }
            0x5364 => {
                g.tick(8); g.alu_cp(0xED);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53A4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5368;
                if g.should_yield() { return; }
                continue;
            }
            0x5368 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5388;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x536D;
                if g.should_yield() { return; }
                continue;
            }
            0x536D => {
                g.tick(16); g.push16(0x5370); g.pc = 0x580C; return;
            }
            0x5370 => {
                g.tick(12); g.write8(0xC0E8, g.a);
                g.tick(16); g.push16(0x5376); g.pc = 0x580C; return;
            }
            0x5376 => {
                g.tick(12); g.write8(0xC0E9, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC0CE, g.a);
                g.tick(12); g.write8(0xC0CF, g.a);
                g.tick(12); g.write8(0xC0D0, g.a);
                g.tick(12); g.write8(0xC0D1, g.a);
                g.tick(12);
                g.pc = 0x53A1;
                if g.should_yield() { return; }
                continue;
            }
            0x5388 => {
                g.tick(16); g.push16(0x538B); g.pc = 0x580C; return;
            }
            0x538B => {
                g.tick(12); g.write8(0xC0EA, g.a);
                g.tick(16); g.push16(0x5391); g.pc = 0x580C; return;
            }
            0x5391 => {
                g.tick(12); g.write8(0xC0EB, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC0D2, g.a);
                g.tick(12); g.write8(0xC0D3, g.a);
                g.tick(12); g.write8(0xC0D4, g.a);
                g.tick(12); g.write8(0xC0D5, g.a);
                g.pc = 0x53A1;
                if g.should_yield() { return; }
            }
            0x53A1 => {
                g.tick(16);
                g.pc = 0x5190;
                return;
            }
            0x53A4 => {
                g.tick(8); g.alu_cp(0xEE);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53B1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53A8;
                if g.should_yield() { return; }
                continue;
            }
            0x53A8 => {
                g.tick(16); g.push16(0x53AB); g.pc = 0x580C; return;
            }
            0x53AB => {
                g.tick(12); g.write8(0xC004, g.a);
                g.tick(16);
                g.pc = 0x5190;
                return;
            }
            0x53B1 => {
                g.tick(8); g.alu_cp(0xEF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53D1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53B5;
                if g.should_yield() { return; }
                continue;
            }
            0x53B5 => {
                g.tick(16); g.push16(0x53B8); g.pc = 0x580C; return;
            }
            0x53B8 => {
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16); g.push16(0x53BD); g.pc = 0x22EC; return;
            }
            0x53BD => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12); g.a = g.read8(0xC003);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53CE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53C4;
                if g.should_yield() { return; }
                continue;
            }
            0x53C4 => {
                g.tick(12); g.a = g.read8(0xC02D);
                g.tick(12); g.write8(0xC003, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC02D, g.a);
                g.pc = 0x53CE;
                if g.should_yield() { return; }
            }
            0x53CE => {
                g.tick(16);
                g.pc = 0x5190;
                return;
            }
            0x53D1 => {
                g.tick(8); g.alu_cp(0xFC);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53EF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53D5;
                if g.should_yield() { return; }
                continue;
            }
            0x53D5 => {
                g.tick(16); g.push16(0x53D8); g.pc = 0x580C; return;
            }
            0x53D8 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC046);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_and(0xC0);
                g.tick(12); g.set_hl(0xC03E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x5190;
                return;
            }
            0x53EF => {
                g.tick(8); g.alu_cp(0xF0);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x53FB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53F3;
                if g.should_yield() { return; }
                continue;
            }
            0x53F3 => {
                g.tick(16); g.push16(0x53F6); g.pc = 0x580C; return;
            }
            0x53F6 => {
                g.tick(8); g.write8(0xFF24, g.a);
                g.tick(16);
                g.pc = 0x5190;
                return;
            }
            0x53FB => {
                g.tick(8); g.alu_cp(0xF8);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x540A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x53FF;
                if g.should_yield() { return; }
                continue;
            }
            0x53FF => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC036);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x5190;
                return;
            }
            0x540A => {
                g.tick(8); g.alu_and(0xF0);
                g.tick(8); g.alu_cp(0xE0);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x541D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5410;
                if g.should_yield() { return; }
                continue;
            }
            0x5410 => {
                g.tick(12); g.set_hl(0xC0D6);
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x5190;
                return;
            }
            0x541D => {
                g.tick(8); g.alu_cp(0x20);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x546A;
                    return;
                }
                g.tick(8);
                g.pc = 0x5421;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_02_5421(g: &mut Gb) {
    loop {
        match g.pc {
            0x5421 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x03);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x546A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5426;
                if g.should_yield() { return; }
                continue;
            }
            0x5426 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC036);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x546A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5430;
                if g.should_yield() { return; }
                continue;
            }
            0x5430 => {
                g.tick(16); g.push16(0x5433); g.pc = 0x54B5; return;
            }
            0x5433 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC03E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x5442); g.pc = 0x5810; return;
            }
            0x5442 => {
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5446); g.pc = 0x580C; return;
            }
            0x5446 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.b = 0x02;
                g.tick(16); g.push16(0x544C); g.pc = 0x5810; return;
            }
            0x544C => {
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5450); g.pc = 0x580C; return;
            }
            0x5450 => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x07);
                g.tick(8); g.a = 0x00;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x545D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5458;
                if g.should_yield() { return; }
                continue;
            }
            0x5458 => {
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x545C); g.pc = 0x580C; return;
            }
            0x545C => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.pc = 0x545D;
                if g.should_yield() { return; }
            }
            0x545D => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x5462); g.pc = 0x55D4; return;
            }
            0x5462 => {
                g.tick(16); g.push16(0x5465); g.pc = 0x55A3; return;
            }
            0x5465 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(16); g.push16(0x5469); g.pc = 0x55F6; return;
            }
            0x5469 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x546A => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5486;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x546F;
                if g.should_yield() { return; }
                continue;
            }
            0x546F => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_cp(0x10);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5486;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5474;
                if g.should_yield() { return; }
                continue;
            }
            0x5474 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC036);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5486;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x547E;
                if g.should_yield() { return; }
                continue;
            }
            0x547E => {
                g.tick(16); g.push16(0x5481); g.pc = 0x580C; return;
            }
            0x5481 => {
                g.tick(8); g.write8(0xFF10, g.a);
                g.tick(16);
                g.pc = 0x5190;
                return;
            }
            0x5486 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54B5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x548B;
                if g.should_yield() { return; }
                continue;
            }
            0x548B => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_and(0xF0);
                g.tick(8); g.alu_cp(0xB0);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54A0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5492;
                if g.should_yield() { return; }
                continue;
            }
            0x5492 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x54B5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5494;
                if g.should_yield() { return; }
                continue;
            }
            0x5494 => {
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(12);
                g.pc = 0x54A8;
                if g.should_yield() { return; }
                continue;
            }
            0x54A0 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x54A8); g.pc = 0x580C; return;
            }
            0x54A8 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xC003);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54B3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54AF;
                if g.should_yield() { return; }
                continue;
            }
            0x54AF => {
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(16); g.push16(0x54B3); g.pc = 0x22EC; return;
            }
            0x54B3 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.pc = 0x54B5;
                if g.should_yield() { return; }
            }
            0x54B5 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(12); g.set_hl(0xC0C6);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.l = v_t;
                g.tick(16); g.push16(0x54C7); g.pc = 0x581F; return;
            }
            0x54C7 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x54D6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54CC;
                if g.should_yield() { return; }
                continue;
            }
            0x54CC => {
                g.tick(12); g.a = g.read8(0xC0E8);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xC0E9);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12);
                g.pc = 0x54E9;
                if g.should_yield() { return; }
                continue;
            }
            0x54D6 => {
                g.tick(8); g.d = 0x01;
                g.tick(8); g.e = 0x00;
                g.tick(8); g.alu_cp(0x07);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x54E9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x54DE;
                if g.should_yield() { return; }
                continue;
            }
            0x54DE => {
                g.tick(16); g.push16(0x54E1); g.pc = 0x5657; return;
            }
            0x54E1 => {
                g.tick(12); g.a = g.read8(0xC0EA);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xC0EB);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.pc = 0x54E9;
                if g.should_yield() { return; }
            }
            0x54E9 => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC0CE);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(16); g.push16(0x54F4); g.pc = 0x581F; return;
            }
            0x54F4 => {
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(12); g.set_hl(0xC0CE);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.set_hl(0xC0B6);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC036);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5513;
                    return;
                }
                g.tick(8);
                g.pc = 0x5509;
                if g.should_yield() { return; }
                continue;
            }
            0x5509 => {
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5513;
                    return;
                }
                g.tick(8);
                g.pc = 0x5511;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_02_5511(g: &mut Gb) {
    loop {
        match g.pc {
            0x5511 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5513 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.alu_and(0xF0);
                g.tick(8); g.alu_cp(0xC0);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x554A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x551A;
                if g.should_yield() { return; }
                continue;
            }
            0x551A => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5527;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x551F;
                if g.should_yield() { return; }
                continue;
            }
            0x551F => {
                g.tick(12); g.set_hl(0xC02A);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5549;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5527;
                if g.should_yield() { return; }
                continue;
            }
            0x5527 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5530;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x552C;
                if g.should_yield() { return; }
                continue;
            }
            0x552C => {
                g.tick(8); g.alu_cp(0x06);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x553D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5530;
                if g.should_yield() { return; }
                continue;
            }
            0x5530 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x596A);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.a = g.read8(0xFF25);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_and(v_t);
                g.tick(8); g.write8(0xFF25, g.a);
                g.tick(12);
                g.pc = 0x5549;
                if g.should_yield() { return; }
                continue;
            }
            0x553D => {
                g.tick(8); g.b = 0x02;
                g.tick(16); g.push16(0x5542); g.pc = 0x5810; return;
            }
            0x5542 => {
                g.tick(8); g.a = 0x08;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.a = 0x80;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x5549;
                if g.should_yield() { return; }
            }
            0x5549 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x554A => {
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC0D6);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(16); g.push16(0x5556); g.pc = 0x5830; return;
            }
            0x5556 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(4, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5563;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5560;
                if g.should_yield() { return; }
                continue;
            }
            0x5560 => {
                g.tick(16); g.push16(0x5563); g.pc = 0x5776; return;
            }
            0x5563 => {
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5578;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5569;
                if g.should_yield() { return; }
                continue;
            }
            0x5569 => {
                g.tick(12); g.set_hl(0xC02A);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5576;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5574;
                if g.should_yield() { return; }
                continue;
            }
            0x5574 => {
                g.tick(12);
                g.pc = 0x5578;
                if g.should_yield() { return; }
                continue;
            }
            0x5576 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5578 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC0DE);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(8); g.b = 0x02;
                g.tick(16); g.push16(0x5584); g.pc = 0x5810; return;
            }
            0x5584 => {
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5588); g.pc = 0x55D4; return;
            }
            0x5588 => {
                g.tick(16); g.push16(0x558B); g.pc = 0x55A3; return;
            }
            0x558B => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x559A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5596;
                if g.should_yield() { return; }
                continue;
            }
            0x5596 => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x559A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5599;
                if g.should_yield() { return; }
                continue;
            }
            0x5599 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x559A;
                if g.should_yield() { return; }
            }
            0x559A => {
                g.tick(12); g.set_hl(0xC066);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x55A2); g.pc = 0x55F6; return;
            }
            0x55A2 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x55A3 => {
                g.tick(8); g.b = 0x00;
                g.tick(16); g.push16(0x55A8); g.pc = 0x5972; return;
            }
            0x55A8 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.a = g.read8(0xFF25);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x07);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55BE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55B2;
                if g.should_yield() { return; }
                continue;
            }
            0x55B2 => {
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x55D0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55B6;
                if g.should_yield() { return; }
                continue;
            }
            0x55B6 => {
                g.tick(12); g.set_hl(0xC02A);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55D0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55BE;
                if g.should_yield() { return; }
                continue;
            }
            0x55BE => {
                g.tick(12); g.a = g.read8(0xC004);
                g.tick(16); g.push16(0x55C4); g.pc = 0x5972; return;
            }
            0x55C4 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_and(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.a = g.read8(0xFF25);
                g.tick(12); g.set_hl(0x596A);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_and(v_t);
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.pc = 0x55D0;
                if g.should_yield() { return; }
            }
            0x55D0 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.write8(0xFF25, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x55D4 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC0B6);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55EF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55E0;
                if g.should_yield() { return; }
                continue;
            }
            0x55E0 => {
                g.tick(8); g.alu_cp(0x06);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55EF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55E4;
                if g.should_yield() { return; }
                continue;
            }
            0x55E4 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_and(0x3F);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_hl(0xC03E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.pc = 0x55EF;
                if g.should_yield() { return; }
            }
            0x55EF => {
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x55F4); g.pc = 0x5810; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_02_55f4(g: &mut Gb) {
    loop {
        match g.pc {
            0x55F4 => {
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x55F6 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55FF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55FB;
                if g.should_yield() { return; }
                continue;
            }
            0x55FB => {
                g.tick(8); g.alu_cp(0x06);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x562C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55FF;
                if g.should_yield() { return; }
                continue;
            }
            0x55FF => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_de(0xC0E6);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x560A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5607;
                if g.should_yield() { return; }
                continue;
            }
            0x5607 => {
                g.tick(12); g.set_de(0xC0E7);
                g.pc = 0x560A;
                if g.should_yield() { return; }
            }
            0x560A => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0x5A16);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(12); g.set_hl(0xFF30);
                g.tick(8); g.b = 0x0F;
                g.tick(8); g.a = 0x00;
                g.tick(8); g.write8(0xFF1A, g.a);
                g.pc = 0x561F;
                if g.should_yield() { return; }
            }
            0x561F => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x561F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5627;
                if g.should_yield() { return; }
                continue;
            }
            0x5627 => {
                g.tick(8); g.a = 0x80;
                g.tick(8); g.write8(0xFF1A, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.pc = 0x562C;
                if g.should_yield() { return; }
            }
            0x562C => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_or(0x80);
                g.tick(8); g.alu_and(0xC7);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.b = 0x03;
                g.tick(16); g.push16(0x5637); g.pc = 0x5810; return;
            }
            0x5637 => {
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x04);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5642;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x563F;
                if g.should_yield() { return; }
                continue;
            }
            0x563F => {
                g.tick(16); g.push16(0x5642); g.pc = 0x567C; return;
            }
            0x5642 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5657 => {
                g.tick(16); g.push16(0x565A); g.pc = 0x56AF; return;
            }
            0x565A => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5661;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x565C;
                if g.should_yield() { return; }
                continue;
            }
            0x565C => {
                g.tick(16); g.push16(0x565F); g.pc = 0x56C3; return;
            }
            0x565F => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5673;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5661;
                if g.should_yield() { return; }
                continue;
            }
            0x5661 => {
                g.tick(8); g.d = 0x00;
                g.tick(12); g.a = g.read8(0xC0F2);
                g.tick(8); g.alu_add(0x80);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x566B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x566A;
                if g.should_yield() { return; }
                continue;
            }
            0x566A => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x566B;
                if g.should_yield() { return; }
            }
            0x566B => {
                g.tick(12); g.write8(0xC0EB, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xC0EA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5673 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC0EB, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xC0EA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x567C => {
                g.tick(16); g.push16(0x567F); g.pc = 0x56AF; return;
            }
            0x567F => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5685;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5681;
                if g.should_yield() { return; }
                continue;
            }
            0x5681 => {
                g.tick(16); g.push16(0x5684); g.pc = 0x56C3; return;
            }
            0x5684 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5685;
                if g.should_yield() { return; }
                continue;
            }
            0x5685 => {
                g.tick(12); g.a = g.read8(0xC0F1);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x568C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x568B;
                if g.should_yield() { return; }
                continue;
            }
            0x568B => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x568C;
                if g.should_yield() { return; }
            }
            0x568C => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5692 => {
                g.tick(16); g.push16(0x5695); g.pc = 0x56AF; return;
            }
            0x5695 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x56AD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5697;
                if g.should_yield() { return; }
                continue;
            }
            0x5697 => {
                g.tick(12); g.set_hl(0xC006);
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8);
                let v_r = g.cb_sla(g.e); g.e = v_r;
                g.tick(8);
                let v_r = g.cb_rl(g.d); g.d = v_r;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_sub(0x01);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_sbc(0x00);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56AD => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56AF => {
                g.tick(12); g.a = g.read8(0xC02A);
                g.tick(8); g.alu_cp(0x14);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x56B8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56B6;
                if g.should_yield() { return; }
                continue;
            }
            0x56B6 => {
                g.tick(12);
                g.pc = 0x56BE;
                if g.should_yield() { return; }
                continue;
            }
            0x56B8 => {
                g.tick(8); g.alu_cp(0x86);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56BE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56BC;
                if g.should_yield() { return; }
                continue;
            }
            0x56BC => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x56C1;
                    return;
                }
                g.tick(8);
                g.pc = 0x56BE;
                if g.should_yield() { return; }
                continue;
            }
            0x56BE => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_02_56c1(g: &mut Gb) {
    loop {
        match g.pc {
            0x56C1 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56C3 => {
                g.tick(12); g.a = g.read8(0xC0EF);
                g.tick(8); g.alu_cp(0x08);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56DC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56CA;
                if g.should_yield() { return; }
                continue;
            }
            0x56CA => {
                g.tick(12); g.a = g.read8(0xC02D);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xC02A);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(8); g.alu_cp(0x9D);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x56DC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56D6;
                if g.should_yield() { return; }
                continue;
            }
            0x56D6 => {
                g.tick(8); g.alu_cp(0xEA);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56DE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56DA;
                if g.should_yield() { return; }
                continue;
            }
            0x56DA => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x56DE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56DC;
                if g.should_yield() { return; }
                continue;
            }
            0x56DC => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56DE => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56E0 => {
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5727;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x56E9;
                if g.should_yield() { return; }
                continue;
            }
            0x56E9 => {
                g.tick(12); g.set_hl(0xC09E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(12); g.set_hl(0xC096);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(12); g.set_hl(0xC07E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_hl(0xC08E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xC086);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x00;
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.a = 0x00;
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_hl(0xC0A6);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x576D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x571A;
                if g.should_yield() { return; }
                continue;
            }
            0x571A => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x575A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x571C;
                if g.should_yield() { return; }
                continue;
            }
            0x571C => {
                g.tick(12); g.set_hl(0xC0AE);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x576D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5725;
                if g.should_yield() { return; }
                continue;
            }
            0x5725 => {
                g.tick(12);
                g.pc = 0x575A;
                if g.should_yield() { return; }
                continue;
            }
            0x5727 => {
                g.tick(12); g.set_hl(0xC09E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.set_hl(0xC096);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(12); g.set_hl(0xC07E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_hl(0xC086);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_hl(0xC0A6);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x576D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5750;
                if g.should_yield() { return; }
                continue;
            }
            0x5750 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x575A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5752;
                if g.should_yield() { return; }
                continue;
            }
            0x5752 => {
                g.tick(12); g.set_hl(0xC0AE);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x576D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x575A;
                if g.should_yield() { return; }
                continue;
            }
            0x575A => {
                g.tick(12); g.set_hl(0xC09E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC096);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(8); g.b = 0x03;
                g.tick(16); g.push16(0x5769); g.pc = 0x5810; return;
            }
            0x5769 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x576D => {
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xEF; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5776 => {
                g.tick(12); g.set_hl(0xC096);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC09E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC0B6);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.set_hl(0xC076);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x578E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x578C;
                if g.should_yield() { return; }
                continue;
            }
            0x578C => {
                g.tick(8); g.a = 0x01;
                g.pc = 0x578E;
                if g.should_yield() { return; }
            }
            0x578E => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC0AE);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(12); g.set_hl(0xC0A6);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x57AA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x579F;
                if g.should_yield() { return; }
                continue;
            }
            0x579F => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x57CD;
                if g.should_yield() { return; }
                continue;
            }
            0x57AA => {
                g.tick(12); g.set_hl(0xC096);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(12); g.set_hl(0xC09E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(12); g.set_hl(0xC0AE);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_hl(0xC0A6);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.pc = 0x57CD;
                if g.should_yield() { return; }
            }
            0x57CD => {
                g.tick(12); g.set_hl(0xC076);
                g.tick(8); g.alu_add_hl(g.bc());
                g.pc = 0x57D1;
                if g.should_yield() { return; }
            }
            0x57D1 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x57D1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57D7;
                if g.should_yield() { return; }
                continue;
            }
            0x57D7 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57DF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57DB;
                if g.should_yield() { return; }
                continue;
            }
            0x57DB => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12);
                g.pc = 0x57D1;
                if g.should_yield() { return; }
                continue;
            }
            0x57DF => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC07E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC086);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC08E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x57F4 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0xC046);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_and(0xC0);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x5806); g.pc = 0x5810; return;
            }
            0x5806 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x3F);
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x580C => {
                g.tick(16); g.push16(0x580F); g.pc = 0x2288; return;
            }
            0x580F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5810 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.set_hl(0x5962);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5818;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5817;
                if g.should_yield() { return; }
                continue;
            }
            0x5817 => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x5818;
                if g.should_yield() { return; }
            }
            0x5818 => {
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.h = 0xFF;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x581F => {
                g.tick(8); g.h = 0x00;
                g.pc = 0x5821;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

