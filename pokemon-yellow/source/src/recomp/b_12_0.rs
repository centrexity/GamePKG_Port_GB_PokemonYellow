// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x12 (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_12_40eb(g: &mut Gb) {
    loop {
        match g.pc {
            0x40EB => {
                g.tick(16); g.push16(0x40EE); g.pc = 0x3C29; return;
            }
            0x40EE => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4102 => {
                g.tick(16); g.push16(0x4105); g.pc = 0x3C29; return;
            }
            0x4105 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x410B => {
                g.tick(12); g.set_hl(0x5B73);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x4113); g.pc = 0x3E84; return;
            }
            0x4113 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4117 => {
                g.tick(12); g.set_hl(0x5BC4);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x411F); g.pc = 0x3E84; return;
            }
            0x411F => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4163 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x4189 => {
                g.tick(12); g.set_hl(0x5E30);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x4191); g.pc = 0x3E84; return;
            }
            0x4191 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x425D => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x42DC => {
                g.tick(16); g.push16(0x42DF); g.pc = 0x3C29; return;
            }
            0x42DF => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x42E0 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD37, g.a);
                g.tick(12); g.set_de(0xCC5B);
                g.tick(12); g.set_hl(0x4310);
                g.pc = 0x42EA;
                if g.should_yield() { return; }
            }
            0x42EA => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x430C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42EE;
                if g.should_yield() { return; }
                continue;
            }
            0x42EE => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0x1C;
                g.tick(16); g.push16(0x42F9); g.pc = 0x3EB4; return;
            }
            0x42F9 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42EA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42FF;
                if g.should_yield() { return; }
                continue;
            }
            0x42FF => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCD37);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x42EA;
                if g.should_yield() { return; }
                continue;
            }
            0x430C => {
                g.tick(8); g.a = 0xFF;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4314 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x43F9);
                g.tick(16); g.push16(0x431F); g.pc = 0x3C36; return;
            }
            0x431F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCC29, g.a);
                g.tick(12); g.a = g.read8(0xCD37);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC28, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCC24, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC25, g.a);
                g.tick(12); g.a = g.read8(0xCD37);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_bc(0x0002);
                g.tick(12); g.set_hl(0x0003);
                g.tick(16); g.push16(0x4346); g.pc = 0x3A74; return;
            }
            0x4346 => {
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(8); g.c = 0x0C;
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(16); g.push16(0x4350); g.pc = 0x16F0; return;
            }
            0x4350 => {
                g.tick(16); g.push16(0x4353); g.pc = 0x231C; return;
            }
            0x4353 => {
                g.tick(16); g.push16(0x4356); g.pc = 0x443D; return;
            }
            0x4356 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x435E); g.pc = 0x3AAB; return;
            }
            0x435E => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4361;
                if g.should_yield() { return; }
                continue;
            }
            0x4361 => {
                g.tick(12); g.set_hl(0xCC5B);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(8); g.alu_cp(0x3C);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x43BE;
                    return;
                }
                g.tick(8);
                g.pc = 0x4372;
                if g.should_yield() { return; }
                continue;
            }
            0x4372 => {
                g.tick(8); g.alu_cp(0x3D);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x439A;
                    return;
                }
                g.tick(8);
                g.pc = 0x4376;
                if g.should_yield() { return; }
                continue;
            }
            0x4376 => {
                g.tick(12); g.a = g.read8(0xD777);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x43E9;
                    return;
                }
                g.tick(8);
                g.pc = 0x437D;
                if g.should_yield() { return; }
                continue;
            }
            0x437D => {
                g.tick(12); g.set_hl(0x4420);
                g.tick(16); g.push16(0x4383); g.pc = 0x3C36; return;
            }
            0x4383 => {
                g.tick(16); g.push16(0x4386); g.pc = 0x43F0; return;
            }
            0x4386 => {
                g.tick(12); g.set_bc(0xF901);
                g.tick(16); g.push16(0x438C); g.pc = 0x3E3F; return;
            }
            0x438C => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x43E2;
                    return;
                }
                g.tick(8);
                g.pc = 0x438E;
                if g.should_yield() { return; }
                continue;
            }
            0x438E => {
                g.tick(12); g.set_hl(0x4426);
                g.tick(16); g.push16(0x4394); g.pc = 0x3C36; return;
            }
            0x4394 => {
                g.tick(12); g.set_hl(0xD777);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_12_439a(g: &mut Gb) {
    loop {
        match g.pc {
            0x439A => {
                g.tick(12); g.a = g.read8(0xD777);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x43E9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x43A1;
                if g.should_yield() { return; }
                continue;
            }
            0x43A1 => {
                g.tick(12); g.set_hl(0x440F);
                g.tick(16); g.push16(0x43A7); g.pc = 0x3C36; return;
            }
            0x43A7 => {
                g.tick(16); g.push16(0x43AA); g.pc = 0x43F0; return;
            }
            0x43AA => {
                g.tick(12); g.set_bc(0xF801);
                g.tick(16); g.push16(0x43B0); g.pc = 0x3E3F; return;
            }
            0x43B0 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x43E2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x43B2;
                if g.should_yield() { return; }
                continue;
            }
            0x43B2 => {
                g.tick(12); g.set_hl(0x4415);
                g.tick(16); g.push16(0x43B8); g.pc = 0x3C36; return;
            }
            0x43B8 => {
                g.tick(12); g.set_hl(0xD777);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x43BE => {
                g.tick(12); g.a = g.read8(0xD777);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x43E9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x43C5;
                if g.should_yield() { return; }
                continue;
            }
            0x43C5 => {
                g.tick(12); g.set_hl(0x43FE);
                g.tick(16); g.push16(0x43CB); g.pc = 0x3C36; return;
            }
            0x43CB => {
                g.tick(16); g.push16(0x43CE); g.pc = 0x43F0; return;
            }
            0x43CE => {
                g.tick(12); g.set_bc(0xD501);
                g.tick(16); g.push16(0x43D4); g.pc = 0x3E3F; return;
            }
            0x43D4 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x43E2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x43D6;
                if g.should_yield() { return; }
                continue;
            }
            0x43D6 => {
                g.tick(12); g.set_hl(0x4404);
                g.tick(16); g.push16(0x43DC); g.pc = 0x3C36; return;
            }
            0x43DC => {
                g.tick(12); g.set_hl(0xD777);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x10; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x43E2 => {
                g.tick(12); g.set_hl(0x4431);
                g.tick(16); g.push16(0x43E8); g.pc = 0x3C36; return;
            }
            0x43E8 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x43E9 => {
                g.tick(12); g.set_hl(0x4437);
                g.tick(16); g.push16(0x43EF); g.pc = 0x3C36; return;
            }
            0x43EF => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x43F0 => {
                g.tick(8); g.b = 0x05;
                g.tick(12); g.set_hl(0x7DBB);
                g.tick(16); g.push16(0x43F8); g.pc = 0x3E84; return;
            }
            0x43F8 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x443D => {
                g.tick(12); g.set_hl(0xCC5B);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFDB, g.a);
                g.pc = 0x4443;
                if g.should_yield() { return; }
            }
            0x4443 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4447;
                if g.should_yield() { return; }
                continue;
            }
            0x4447 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x444E); g.pc = 0x2EC4; return;
            }
            0x444E => {
                g.tick(12); g.set_hl(0xC3CA);
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(12); g.set_bc(0x0028);
                g.tick(16); g.push16(0x4459); g.pc = 0x3A74; return;
            }
            0x4459 => {
                g.tick(12); g.set_de(0xCD6D);
                g.tick(16); g.push16(0x445F); g.pc = 0x1723; return;
            }
            0x445F => {
                g.tick(12); g.set_hl(0xFFDB);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x4443;
                if g.should_yield() { return; }
                continue;
            }
            0x4478 => {
                g.tick(16); g.push16(0x447B); g.pc = 0x42E0; return;
            }
            0x447B => {
                g.tick(12); g.a = g.read8(0xCD37);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x449A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4481;
                if g.should_yield() { return; }
                continue;
            }
            0x4481 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_hl(0x44A8);
                g.tick(16); g.push16(0x448C); g.pc = 0x3C36; return;
            }
            0x448C => {
                g.tick(16); g.push16(0x448F); g.pc = 0x35EF; return;
            }
            0x448F => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x44A0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4495;
                if g.should_yield() { return; }
                continue;
            }
            0x4495 => {
                g.tick(16); g.push16(0x4498); g.pc = 0x4314; return;
            }
            0x4498 => {
                g.tick(12);
                g.pc = 0x44A0;
                if g.should_yield() { return; }
                continue;
            }
            0x449A => {
                g.tick(12); g.set_hl(0x44A3);
                g.tick(16); g.push16(0x44A0); g.pc = 0x3C36; return;
            }
            0x44A0 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x450B => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(8); g.push16(g.hl());
                if !g.flag_z() {
                    g.tick(16); g.push16(0x4516); g.pc = 0x4527; return;
                }
                g.tick(12);
                g.pc = 0x4516;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_12_4516(g: &mut Gb) {
    loop {
        match g.pc {
            0x4516 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x451E); g.pc = 0x455F; return;
                }
                g.tick(12);
                g.pc = 0x451E;
                if g.should_yield() { return; }
                continue;
            }
            0x451E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF0C, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4527 => {
                g.tick(12); g.set_hl(0xD3AE);
                g.tick(12); g.a = g.read8(0xD73A);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD73B);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16); g.push16(0x4535); g.pc = 0x4535; return;
            }
            0x4535 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x453C => {
                g.tick(12); g.set_hl(0x454E);
                g.tick(16); g.push16(0x4542); g.pc = 0x293D; return;
            }
            0x4542 => {
                g.tick(12); g.set_hl(0x4555);
                g.tick(12); g.set_de(0xCC5B);
                g.tick(12); g.set_bc(0x000A);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x455F => {
                g.tick(8); g.b = 0x1D;
                g.tick(12); g.set_hl(0x5F07);
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x456A => {
                g.tick(16); g.push16(0x456D); g.pc = 0x453C; return;
            }
            0x456D => {
                g.tick(12); g.set_hl(0x4555);
                g.tick(8); g.a = 0x61;
                g.tick(16); g.push16(0x4575); g.pc = 0x3EB4; return;
            }
            0x4575 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x459F => {
                g.tick(16); g.push16(0x45A2); g.pc = 0x3C29; return;
            }
            0x45A2 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x45B2 => {
                g.tick(8); g.a = 0x4D;
                g.tick(16); g.push16(0x45B7); g.pc = 0x118B; return;
            }
            0x45B7 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x45BB => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5E70);
                g.tick(16); g.push16(0x45C3); g.pc = 0x3E84; return;
            }
            0x45C3 => {
                g.tick(12); g.a = g.read8(0xD46F);
                g.tick(8); g.alu_cp(0xFB);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x45D9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x45CA;
                if g.should_yield() { return; }
                continue;
            }
            0x45CA => {
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x45CF); g.pc = 0x372F; return;
            }
            0x45CF => {
                g.tick(8); g.e = 0x16;
                g.tick(12); g.set_hl(0x4000);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x45D9); g.pc = 0x3E84; return;
            }
            0x45D9 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x45E1 => {
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x45E6); g.pc = 0x118B; return;
            }
            0x45E6 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x45EE => {
                g.tick(8); g.a = 0x0F;
                g.tick(16); g.push16(0x45F3); g.pc = 0x118B; return;
            }
            0x45F3 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4666 => {
                g.tick(16); g.push16(0x4669); g.pc = 0x3C29; return;
            }
            0x4669 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x46BC => {
                g.tick(16); g.push16(0x46BF); g.pc = 0x3C29; return;
            }
            0x46BF => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x46C0 => {
                g.tick(12); g.set_hl(0xD2F6);
                g.tick(8); g.b = 0x13;
                g.tick(16); g.push16(0x46C8); g.pc = 0x2A81; return;
            }
            0x46C8 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x46DD => {
                g.tick(16); g.push16(0x46E0); g.pc = 0x46C0; return;
            }
            0x46E0 => {
                g.tick(8); g.alu_cp(0x96);
                g.tick(12); g.set_hl(0x46F5);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x46EA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x46E7;
                if g.should_yield() { return; }
                continue;
            }
            0x46E7 => {
                g.tick(12); g.set_hl(0x46F0);
                g.pc = 0x46EA;
                if g.should_yield() { return; }
            }
            0x46EA => {
                g.tick(16); g.push16(0x46ED); g.pc = 0x3C36; return;
            }
            0x46ED => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x46FB => {
                g.tick(16); g.push16(0x46FE); g.pc = 0x46C0; return;
            }
            0x46FE => {
                g.tick(8); g.alu_cp(0x96);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4707;
                    return;
                }
                g.tick(8);
                g.pc = 0x4702;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_12_4702(g: &mut Gb) {
    loop {
        match g.pc {
            0x4702 => {
                g.tick(12); g.set_hl(0x4757);
                g.tick(12);
                g.pc = 0x4751;
                if g.should_yield() { return; }
                continue;
            }
            0x4707 => {
                g.tick(12); g.set_hl(0x475C);
                g.tick(16); g.push16(0x470D); g.pc = 0x3C36; return;
            }
            0x470D => {
                g.tick(16); g.push16(0x4710); g.pc = 0x35EF; return;
            }
            0x4710 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x474E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4716;
                if g.should_yield() { return; }
                continue;
            }
            0x4716 => {
                g.tick(16); g.push16(0x4719); g.pc = 0x36EC; return;
            }
            0x4719 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x4CB1);
                g.tick(8); g.b = 0x3A;
                g.tick(16); g.push16(0x472A); g.pc = 0x3E84; return;
            }
            0x472A => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x4732); g.pc = 0x3DD8; return;
            }
            0x4732 => {
                g.tick(16); g.push16(0x4735); g.pc = 0x2F83; return;
            }
            0x4735 => {
                g.tick(16); g.push16(0x4738); g.pc = 0x3DC2; return;
            }
            0x4738 => {
                g.tick(16); g.push16(0x473B); g.pc = 0x36F8; return;
            }
            0x473B => {
                g.tick(16); g.push16(0x473E); g.pc = 0x3DDB; return;
            }
            0x473E => {
                g.tick(16); g.push16(0x4741); g.pc = 0x3DE0; return;
            }
            0x4741 => {
                g.tick(12); g.set_hl(0x476B);
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4751;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4749;
                if g.should_yield() { return; }
                continue;
            }
            0x4749 => {
                g.tick(12); g.set_hl(0x4766);
                g.tick(12);
                g.pc = 0x4751;
                if g.should_yield() { return; }
                continue;
            }
            0x474E => {
                g.tick(12); g.set_hl(0x4761);
                g.pc = 0x4751;
                if g.should_yield() { return; }
            }
            0x4751 => {
                g.tick(16); g.push16(0x4754); g.pc = 0x3C36; return;
            }
            0x4754 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4771 => {
                g.tick(16); g.push16(0x4774); g.pc = 0x46C0; return;
            }
            0x4774 => {
                g.tick(8); g.alu_cp(0x96);
                g.tick(12); g.set_hl(0x4789);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x477E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x477B;
                if g.should_yield() { return; }
                continue;
            }
            0x477B => {
                g.tick(12); g.set_hl(0x4784);
                g.pc = 0x477E;
                if g.should_yield() { return; }
            }
            0x477E => {
                g.tick(16); g.push16(0x4781); g.pc = 0x3C36; return;
            }
            0x4781 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x478F => {
                g.tick(16); g.push16(0x4792); g.pc = 0x46C0; return;
            }
            0x4792 => {
                g.tick(8); g.alu_cp(0x96);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x479B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4796;
                if g.should_yield() { return; }
                continue;
            }
            0x4796 => {
                g.tick(12); g.set_hl(0x47B1);
                g.tick(12);
                g.pc = 0x47AB;
                if g.should_yield() { return; }
                continue;
            }
            0x479B => {
                g.tick(12); g.set_hl(0x47B6);
                g.tick(16); g.push16(0x47A1); g.pc = 0x3C36; return;
            }
            0x47A1 => {
                g.tick(16); g.push16(0x47A4); g.pc = 0x3DDB; return;
            }
            0x47A4 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_hl(0x47CC);
                g.pc = 0x47AB;
                if g.should_yield() { return; }
            }
            0x47AB => {
                g.tick(16); g.push16(0x47AE); g.pc = 0x3C36; return;
            }
            0x47AE => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x47BC => {
                g.tick(12); g.set_hl(0x6714);
                g.tick(8); g.b = 0x15;
                g.tick(16); g.push16(0x47C4); g.pc = 0x3E84; return;
            }
            0x47C4 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x47D2 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5EF3);
                g.tick(16); g.push16(0x47DA); g.pc = 0x3E84; return;
            }
            0x47DA => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x47DE => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5EFF);
                g.tick(16); g.push16(0x47E6); g.pc = 0x3E84; return;
            }
            0x47E6 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_12_47ea(g: &mut Gb) {
    loop {
        match g.pc {
            0x47EA => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5F0B);
                g.tick(16); g.push16(0x47F2); g.pc = 0x3E84; return;
            }
            0x47F2 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x47F6 => {
                g.tick(8); g.b = 0x3C;
                g.tick(12); g.set_hl(0x5F17);
                g.tick(16); g.push16(0x47FE); g.pc = 0x3E84; return;
            }
            0x47FE => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x486D => {
                g.tick(16); g.push16(0x4870); g.pc = 0x3C29; return;
            }
            0x4870 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x48BB => {
                g.tick(16); g.push16(0x48BE); g.pc = 0x2156; return;
            }
            0x48BE => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x48D8 => {
                g.tick(12); g.set_hl(0x4F12);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x48E0); g.pc = 0x3E84; return;
            }
            0x48E0 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4921 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x492B); g.pc = 0x493E; return;
                }
                g.tick(12);
                g.pc = 0x492B;
                if g.should_yield() { return; }
                continue;
            }
            0x492B => {
                g.tick(16); g.push16(0x492E); g.pc = 0x3C29; return;
            }
            0x492E => {
                g.tick(12); g.set_hl(0x49D3);
                g.tick(12); g.set_de(0x4965);
                g.tick(12); g.a = g.read8(0xD5FE);
                g.tick(16); g.push16(0x493A); g.pc = 0x30FC; return;
            }
            0x493A => {
                g.tick(12); g.write8(0xD5FE, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x493E => {
                g.tick(12); g.set_hl(0x4947);
                g.tick(12); g.set_de(0x4954);
                g.tick(16);
                g.pc = 0x311B;
                return;
            }
            0x495A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xD5FE, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x497A => {
                g.tick(8); g.a = 0x09;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4981); g.pc = 0x2817; return;
            }
            0x4981 => {
                g.tick(12); g.set_hl(0xD77B);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(12); g.set_bc(0xDD01);
                g.tick(16); g.push16(0x498C); g.pc = 0x3E3F; return;
            }
            0x498C => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x499C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x498E;
                if g.should_yield() { return; }
                continue;
            }
            0x498E => {
                g.tick(8); g.a = 0x0A;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4995); g.pc = 0x2817; return;
            }
            0x4995 => {
                g.tick(12); g.set_hl(0xD77B);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x49A3;
                if g.should_yield() { return; }
                continue;
            }
            0x499C => {
                g.tick(8); g.a = 0x0B;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x49A3); g.pc = 0x2817; return;
            }
            0x49A3 => {
                g.tick(12); g.set_hl(0xD355);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD729);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD77B);
                g.tick(8); g.alu_or(0xFC);
                g.tick(12); g.write8(0xD77B, g.a);
                g.tick(12); g.set_hl(0xD77C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x495A;
                if g.should_yield() { return; }
                continue;
            }
            0x4A29 => {
                g.tick(12); g.a = g.read8(0xD77B);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A44;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A30;
                if g.should_yield() { return; }
                continue;
            }
            0x4A30 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A3C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A34;
                if g.should_yield() { return; }
                continue;
            }
            0x4A34 => {
                if g.flag_z() {
                    g.tick(16); g.push16(0x4A37); g.pc = 0x497A; return;
                }
                g.tick(12);
                g.pc = 0x4A37;
                if g.should_yield() { return; }
                continue;
            }
            0x4A37 => {
                g.tick(16); g.push16(0x4A3A); g.pc = 0x2FDE; return;
            }
            0x4A3A => {
                g.tick(12);
                g.pc = 0x4A72;
                if g.should_yield() { return; }
                continue;
            }
            0x4A3C => {
                g.tick(12); g.set_hl(0x4A7F);
                g.tick(16); g.push16(0x4A42); g.pc = 0x3C36; return;
            }
            0x4A42 => {
                g.tick(12);
                g.pc = 0x4A72;
                if g.should_yield() { return; }
                continue;
            }
            0x4A44 => {
                g.tick(12); g.set_hl(0x4A75);
                g.tick(16); g.push16(0x4A4A); g.pc = 0x3C36; return;
            }
            0x4A4A => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x4A7A);
                g.tick(12); g.set_de(0x4A7A);
                g.tick(16); g.push16(0x4A5A); g.pc = 0x32F0; return;
            }
            0x4A5A => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x4A62); g.pc = 0x3306; return;
            }
            0x4A62 => {
                g.tick(16); g.push16(0x4A65); g.pc = 0x3273; return;
            }
            0x4A65 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xD05B, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD5FE, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.pc = 0x4A72;
                if g.should_yield() { return; }
            }
            0x4A72 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_12_4a99(g: &mut Gb) {
    loop {
        match g.pc {
            0x4A99 => {
                g.tick(12); g.set_hl(0x49D3);
                g.tick(16); g.push16(0x4A9F); g.pc = 0x3168; return;
            }
            0x4A9F => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4AB2 => {
                g.tick(12); g.set_hl(0x49DF);
                g.tick(16); g.push16(0x4AB8); g.pc = 0x3168; return;
            }
            0x4AB8 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4ACB => {
                g.tick(12); g.set_hl(0x49EB);
                g.tick(16); g.push16(0x4AD1); g.pc = 0x3168; return;
            }
            0x4AD1 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4AE4 => {
                g.tick(12); g.set_hl(0x49F7);
                g.tick(16); g.push16(0x4AEA); g.pc = 0x3168; return;
            }
            0x4AEA => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4AFD => {
                g.tick(12); g.set_hl(0x4A03);
                g.tick(16); g.push16(0x4B03); g.pc = 0x3168; return;
            }
            0x4B03 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4B16 => {
                g.tick(12); g.set_hl(0x4A0F);
                g.tick(16); g.push16(0x4B1C); g.pc = 0x3168; return;
            }
            0x4B1C => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4B2F => {
                g.tick(12); g.set_hl(0x4A1B);
                g.tick(16); g.push16(0x4B35); g.pc = 0x3168; return;
            }
            0x4B35 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4BD4 => {
                g.tick(16); g.push16(0x4BD7); g.pc = 0x4BE6; return;
            }
            0x4BD7 => {
                g.tick(16); g.push16(0x4BDA); g.pc = 0x4C03; return;
            }
            0x4BDA => {
                g.tick(16); g.push16(0x4BDD); g.pc = 0x3C29; return;
            }
            0x4BDD => {
                g.tick(12); g.set_hl(0x4C29);
                g.tick(12); g.a = g.read8(0xD65E);
                g.tick(16);
                g.pc = 0x3D93;
                return;
            }
            0x4BE6 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4BEE;
                if g.should_yield() { return; }
                continue;
            }
            0x4BEE => {
                g.tick(16); g.push16(0x4BF1); g.pc = 0x3E6D; return;
            }
            0x4BF1 => {
                g.tick(8); g.a = g.read8(0xFFD3);
                g.tick(8); g.alu_cp(0x07);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4BF9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BF7;
                if g.should_yield() { return; }
                continue;
            }
            0x4BF7 => {
                g.tick(8); g.a = 0x08;
                g.pc = 0x4BF9;
                if g.should_yield() { return; }
            }
            0x4BF9 => {
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD05, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C03 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4C0B;
                if g.should_yield() { return; }
                continue;
            }
            0x4C0B => {
                g.tick(12); g.a = g.read8(0xD77D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4C11;
                if g.should_yield() { return; }
                continue;
            }
            0x4C11 => {
                g.tick(8); g.a = 0x2A;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0208);
                g.tick(8); g.a = 0x17;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x4C1E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xD65E, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C2F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C30 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4C1E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4C38;
                if g.should_yield() { return; }
                continue;
            }
            0x4C38 => {
                g.tick(8); g.a = 0xF0;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x0D;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4C44); g.pc = 0x2817; return;
            }
            0x4C44 => {
                g.tick(8); g.a = 0x0B;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4C4B); g.pc = 0x353E; return;
            }
            0x4C4B => {
                g.tick(12); g.set_de(0x4C7E);
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_cp(0x06);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C5A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C55;
                if g.should_yield() { return; }
                continue;
            }
            0x4C55 => {
                g.tick(12); g.set_de(0x4C87);
                g.tick(12);
                g.pc = 0x4C71;
                return;
            }
            0x4C5A => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0x08);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C66;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C61;
                if g.should_yield() { return; }
                continue;
            }
            0x4C61 => {
                g.tick(12); g.set_de(0x4C87);
                g.tick(12);
                g.pc = 0x4C71;
                return;
            }
            0x4C66 => {
                g.tick(12); g.set_hl(0x5F23);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x4C6E); g.pc = 0x3E84; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_12_4c6e(g: &mut Gb) {
    loop {
        match g.pc {
            0x4C6E => {
                g.tick(12); g.set_de(0x4C7E);
                g.pc = 0x4C71;
                if g.should_yield() { return; }
            }
            0x4C71 => {
                g.tick(8); g.a = 0x0B;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x4C78); g.pc = 0x363D; return;
            }
            0x4C78 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD65E, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C8D => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4C93;
                if g.should_yield() { return; }
                continue;
            }
            0x4C93 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x46;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x4CA1); g.pc = 0x3EB4; return;
            }
            0x4CA1 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD65E, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4CCE => {
                g.tick(16); g.push16(0x4CD1); g.pc = 0x4F42; return;
            }
            0x4CD1 => {
                g.tick(12); g.set_hl(0x4D46);
                g.tick(16); g.push16(0x4CD7); g.pc = 0x3C36; return;
            }
            0x4CD7 => {
                g.tick(16); g.push16(0x4CDA); g.pc = 0x35EF; return;
            }
            0x4CDA => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4D33;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CE0;
                if g.should_yield() { return; }
                continue;
            }
            0x4CE0 => {
                g.tick(8); g.b = 0x45;
                g.tick(16); g.push16(0x4CE5); g.pc = 0x3422; return;
            }
            0x4CE5 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4D3D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CE7;
                if g.should_yield() { return; }
                continue;
            }
            0x4CE7 => {
                g.tick(16); g.push16(0x4CEA); g.pc = 0x4FB7; return;
            }
            0x4CEA => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4D38;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CEC;
                if g.should_yield() { return; }
                continue;
            }
            0x4CEC => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF9F, g.a);
                g.tick(8); g.write8(0xFFA1, g.a);
                g.tick(8); g.a = 0x10;
                g.tick(8); g.write8(0xFFA0, g.a);
                g.tick(16); g.push16(0x4CF8); g.pc = 0x35C3; return;
            }
            0x4CF8 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4CFF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CFA;
                if g.should_yield() { return; }
                continue;
            }
            0x4CFA => {
                g.tick(12); g.set_hl(0x4D55);
                g.tick(12);
                g.pc = 0x4D40;
                if g.should_yield() { return; }
                continue;
            }
            0x4CFF => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF9F, g.a);
                g.tick(8); g.write8(0xFFA1, g.a);
                g.tick(8); g.a = 0x10;
                g.tick(8); g.write8(0xFFA0, g.a);
                g.tick(12); g.set_hl(0xFFA1);
                g.tick(12); g.set_de(0xD348);
                g.tick(8); g.c = 0x03;
                g.tick(8); g.a = 0x0C;
                g.tick(16); g.push16(0x4D15); g.pc = 0x3EB4; return;
            }
            0x4D15 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF9F, g.a);
                g.tick(8); g.write8(0xFFA0, g.a);
                g.tick(8); g.a = 0x50;
                g.tick(8); g.write8(0xFFA1, g.a);
                g.tick(12); g.set_de(0xD5A4);
                g.tick(12); g.set_hl(0xFFA1);
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0x0B;
                g.tick(16); g.push16(0x4D2B); g.pc = 0x3EB4; return;
            }
            0x4D2B => {
                g.tick(16); g.push16(0x4D2E); g.pc = 0x4F42; return;
            }
            0x4D2E => {
                g.tick(12); g.set_hl(0x4D4B);
                g.tick(12);
                g.pc = 0x4D40;
                if g.should_yield() { return; }
                continue;
            }
            0x4D33 => {
                g.tick(12); g.set_hl(0x4D50);
                g.tick(12);
                g.pc = 0x4D40;
                if g.should_yield() { return; }
                continue;
            }
            0x4D38 => {
                g.tick(12); g.set_hl(0x4D5A);
                g.tick(12);
                g.pc = 0x4D40;
                if g.should_yield() { return; }
                continue;
            }
            0x4D3D => {
                g.tick(12); g.set_hl(0x4D5F);
                g.pc = 0x4D40;
                if g.should_yield() { return; }
            }
            0x4D40 => {
                g.tick(16); g.push16(0x4D43); g.pc = 0x3C36; return;
            }
            0x4D43 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4D6F => {
                g.tick(12); g.a = g.read8(0xD77D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DAD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D76;
                if g.should_yield() { return; }
                continue;
            }
            0x4D76 => {
                g.tick(12); g.set_hl(0x4DC0);
                g.tick(16); g.push16(0x4D7C); g.pc = 0x3C36; return;
            }
            0x4D7C => {
                g.tick(8); g.b = 0x45;
                g.tick(16); g.push16(0x4D81); g.pc = 0x3422; return;
            }
            0x4D81 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DB7;
                    return;
                }
                g.tick(8);
                g.pc = 0x4D83;
                if g.should_yield() { return; }
                continue;
            }
            0x4D83 => {
                g.tick(16); g.push16(0x4D86); g.pc = 0x4FB7; return;
            }
            0x4D86 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4DB2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D88;
                if g.should_yield() { return; }
                continue;
            }
            0x4D88 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF9F, g.a);
                g.tick(8); g.write8(0xFFA0, g.a);
                g.tick(8); g.a = 0x10;
                g.tick(8); g.write8(0xFFA1, g.a);
                g.tick(12); g.set_de(0xD5A4);
                g.tick(12); g.set_hl(0xFFA1);
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0x0B;
                g.tick(16); g.push16(0x4D9E); g.pc = 0x3EB4; return;
            }
            0x4D9E => {
                g.tick(12); g.set_hl(0xD77D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_hl(0x4DC5);
                g.tick(12);
                g.pc = 0x4DBA;
                return;
            }
            0x4DAD => {
                g.tick(12); g.set_hl(0x4DD0);
                g.tick(12);
                g.pc = 0x4DBA;
                return;
            }
            0x4DB2 => {
                g.tick(12); g.set_hl(0x4DCB);
                g.tick(12);
                g.pc = 0x4DBA;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_12_4db7(g: &mut Gb) {
    loop {
        match g.pc {
            0x4DB7 => {
                g.tick(12); g.set_hl(0x4F3D);
                g.pc = 0x4DBA;
                if g.should_yield() { return; }
            }
            0x4DBA => {
                g.tick(16); g.push16(0x4DBD); g.pc = 0x3C36; return;
            }
            0x4DBD => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4DDB => {
                g.tick(12); g.a = g.read8(0xD77B);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                g.tick(12); g.set_hl(0x4DEE);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DE8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DE5;
                if g.should_yield() { return; }
                continue;
            }
            0x4DE5 => {
                g.tick(12); g.set_hl(0x4DF3);
                g.pc = 0x4DE8;
                if g.should_yield() { return; }
            }
            0x4DE8 => {
                g.tick(16); g.push16(0x4DEB); g.pc = 0x3C36; return;
            }
            0x4DEB => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4DFE => {
                g.tick(12); g.a = g.read8(0xD77D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E37;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E05;
                if g.should_yield() { return; }
                continue;
            }
            0x4E05 => {
                g.tick(12); g.set_hl(0x4E4A);
                g.tick(16); g.push16(0x4E0B); g.pc = 0x3C36; return;
            }
            0x4E0B => {
                g.tick(8); g.b = 0x45;
                g.tick(16); g.push16(0x4E10); g.pc = 0x3422; return;
            }
            0x4E10 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E41;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E12;
                if g.should_yield() { return; }
                continue;
            }
            0x4E12 => {
                g.tick(16); g.push16(0x4E15); g.pc = 0x4FB7; return;
            }
            0x4E15 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4E3C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E17;
                if g.should_yield() { return; }
                continue;
            }
            0x4E17 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF9F, g.a);
                g.tick(8); g.write8(0xFFA0, g.a);
                g.tick(8); g.a = 0x20;
                g.tick(8); g.write8(0xFFA1, g.a);
                g.tick(12); g.set_de(0xD5A4);
                g.tick(12); g.set_hl(0xFFA1);
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0x0B;
                g.tick(16); g.push16(0x4E2D); g.pc = 0x3EB4; return;
            }
            0x4E2D => {
                g.tick(12); g.set_hl(0xD77D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x10; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x4E4F);
                g.tick(12);
                g.pc = 0x4E44;
                if g.should_yield() { return; }
                continue;
            }
            0x4E37 => {
                g.tick(12); g.set_hl(0x4E5A);
                g.tick(12);
                g.pc = 0x4E44;
                if g.should_yield() { return; }
                continue;
            }
            0x4E3C => {
                g.tick(12); g.set_hl(0x4E55);
                g.tick(12);
                g.pc = 0x4E44;
                if g.should_yield() { return; }
                continue;
            }
            0x4E41 => {
                g.tick(12); g.set_hl(0x4F3D);
                g.pc = 0x4E44;
                if g.should_yield() { return; }
            }
            0x4E44 => {
                g.tick(16); g.push16(0x4E47); g.pc = 0x3C36; return;
            }
            0x4E47 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4E60 => {
                g.tick(12); g.a = g.read8(0xD77D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E99;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E67;
                if g.should_yield() { return; }
                continue;
            }
            0x4E67 => {
                g.tick(12); g.set_hl(0x4EAC);
                g.tick(16); g.push16(0x4E6D); g.pc = 0x3C36; return;
            }
            0x4E6D => {
                g.tick(8); g.b = 0x45;
                g.tick(16); g.push16(0x4E72); g.pc = 0x3422; return;
            }
            0x4E72 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EA3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E74;
                if g.should_yield() { return; }
                continue;
            }
            0x4E74 => {
                g.tick(16); g.push16(0x4E77); g.pc = 0x4FB7; return;
            }
            0x4E77 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E9E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E79;
                if g.should_yield() { return; }
                continue;
            }
            0x4E79 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF9F, g.a);
                g.tick(8); g.write8(0xFFA0, g.a);
                g.tick(8); g.a = 0x20;
                g.tick(8); g.write8(0xFFA1, g.a);
                g.tick(12); g.set_de(0xD5A4);
                g.tick(12); g.set_hl(0xFFA1);
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0x0B;
                g.tick(16); g.push16(0x4E8F); g.pc = 0x3EB4; return;
            }
            0x4E8F => {
                g.tick(12); g.set_hl(0xD77D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x4EB1);
                g.tick(12);
                g.pc = 0x4EA6;
                if g.should_yield() { return; }
                continue;
            }
            0x4E99 => {
                g.tick(12); g.set_hl(0x4EBC);
                g.tick(12);
                g.pc = 0x4EA6;
                if g.should_yield() { return; }
                continue;
            }
            0x4E9E => {
                g.tick(12); g.set_hl(0x4EB7);
                g.tick(12);
                g.pc = 0x4EA6;
                if g.should_yield() { return; }
                continue;
            }
            0x4EA3 => {
                g.tick(12); g.set_hl(0x4F3D);
                g.pc = 0x4EA6;
                if g.should_yield() { return; }
            }
            0x4EA6 => {
                g.tick(16); g.push16(0x4EA9); g.pc = 0x3C36; return;
            }
            0x4EA9 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4EC2 => {
                g.tick(12); g.set_hl(0x4EF2);
                g.tick(16); g.push16(0x4EC8); g.pc = 0x3C36; return;
            }
            0x4EC8 => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x4EF7);
                g.tick(12); g.set_de(0x4EF7);
                g.tick(16); g.push16(0x4ED8); g.pc = 0x32F0; return;
            }
            0x4ED8 => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(16); g.push16(0x4EE0); g.pc = 0x3306; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

