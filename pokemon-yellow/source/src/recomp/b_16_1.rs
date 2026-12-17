// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x16 (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_16_5cde(g: &mut Gb) {
    loop {
        match g.pc {
            0x5CDE => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD73E);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFE0, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x5CEA;
                if g.should_yield() { return; }
            }
            0x5CEA => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D06;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5CEF;
                if g.should_yield() { return; }
                continue;
            }
            0x5CEF => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xFFE0);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5CFB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5CF8;
                if g.should_yield() { return; }
                continue;
            }
            0x5CF8 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x5CEA;
                if g.should_yield() { return; }
                continue;
            }
            0x5CFB => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5CEA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5CFF;
                if g.should_yield() { return; }
                continue;
            }
            0x5CFF => {
                g.tick(12); g.set_hl(0xD73E);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D06 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFE0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D0A => {
                g.tick(12); g.set_hl(0xD825);
                g.tick(8); g.a = g.read8(0xFFE0);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5D11;
                if g.should_yield() { return; }
                continue;
            }
            0x5D11 => {
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D18;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D15;
                if g.should_yield() { return; }
                continue;
            }
            0x5D15 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D18 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D5D => {
                g.tick(12); g.a = g.read8(0xD825);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D7F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D64;
                if g.should_yield() { return; }
                continue;
            }
            0x5D64 => {
                g.tick(12); g.set_hl(0x5D88);
                g.tick(16); g.push16(0x5D6A); g.pc = 0x3C36; return;
            }
            0x5D6A => {
                g.tick(12); g.set_bc(0xEC01);
                g.tick(16); g.push16(0x5D70); g.pc = 0x3E3F; return;
            }
            0x5D70 => {
                g.tick(12); g.set_hl(0x5D98);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5D82;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D75;
                if g.should_yield() { return; }
                continue;
            }
            0x5D75 => {
                g.tick(12); g.set_hl(0xD825);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5D8D);
                g.tick(12);
                g.pc = 0x5D82;
                if g.should_yield() { return; }
                continue;
            }
            0x5D7F => {
                g.tick(12); g.set_hl(0x5D93);
                g.pc = 0x5D82;
                if g.should_yield() { return; }
            }
            0x5D82 => {
                g.tick(16); g.push16(0x5D85); g.pc = 0x3C36; return;
            }
            0x5D85 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5D9E => {
                g.tick(12); g.set_hl(0x5D2B);
                g.tick(16); g.push16(0x5DA4); g.pc = 0x3168; return;
            }
            0x5DA4 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5DA8 => {
                g.tick(12); g.set_hl(0x5D37);
                g.tick(16); g.push16(0x5DAE); g.pc = 0x3168; return;
            }
            0x5DAE => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5DB2 => {
                g.tick(12); g.set_hl(0x5D43);
                g.tick(16); g.push16(0x5DB8); g.pc = 0x3168; return;
            }
            0x5DB8 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5DBC => {
                g.tick(12); g.set_hl(0x5D4F);
                g.tick(16); g.push16(0x5DC2); g.pc = 0x3168; return;
            }
            0x5DC2 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5EF6 => {
                g.tick(16); g.push16(0x5EF9); g.pc = 0x5F0C; return;
            }
            0x5EF9 => {
                g.tick(16); g.push16(0x5EFC); g.pc = 0x3C29; return;
            }
            0x5EFC => {
                g.tick(12); g.set_hl(0x5F67);
                g.tick(12); g.set_de(0x5F59);
                g.tick(12); g.a = g.read8(0xD643);
                g.tick(16); g.push16(0x5F08); g.pc = 0x30FC; return;
            }
            0x5F08 => {
                g.tick(12); g.write8(0xD643, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F0C => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5F14;
                if g.should_yield() { return; }
                continue;
            }
            0x5F14 => {
                g.tick(12); g.set_hl(0x5F43);
                g.tick(16); g.push16(0x5F1A); g.pc = 0x5CDE; return;
            }
            0x5F1A => {
                g.tick(16); g.push16(0x5F1D); g.pc = 0x5F48; return;
            }
            0x5F1D => {
                g.tick(12); g.a = g.read8(0xD827);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5F33;
                    return;
                }
                g.tick(8);
                g.pc = 0x5F24;
                if g.should_yield() { return; }
                continue;
            }
            0x5F24 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x5F;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0404);
                g.tick(8); g.a = 0x17;
                g.tick(16); g.push16(0x5F32); g.pc = 0x3EB4; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_16_5f32(g: &mut Gb) {
    loop {
        match g.pc {
            0x5F32 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x5F33;
                if g.should_yield() { return; }
            }
            0x5F33 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5F36;
                if g.should_yield() { return; }
                continue;
            }
            0x5F36 => {
                g.tick(8); g.a = 0x5F;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0408);
                g.tick(8); g.a = 0x17;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x5F48 => {
                g.tick(12); g.set_hl(0xD827);
                g.tick(8); g.a = g.read8(0xFFE0);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5F4F;
                if g.should_yield() { return; }
                continue;
            }
            0x5F4F => {
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5F56;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F53;
                if g.should_yield() { return; }
                continue;
            }
            0x5F53 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F56 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5F81 => {
                g.tick(12); g.a = g.read8(0xD837);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                g.tick(12); g.set_hl(0x5F99);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5F8E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5F8B;
                if g.should_yield() { return; }
                continue;
            }
            0x5F8B => {
                g.tick(12); g.set_hl(0x5F94);
                g.pc = 0x5F8E;
                if g.should_yield() { return; }
            }
            0x5F8E => {
                g.tick(16); g.push16(0x5F91); g.pc = 0x3C36; return;
            }
            0x5F91 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5F9F => {
                g.tick(12); g.set_hl(0x5F67);
                g.tick(16); g.push16(0x5FA5); g.pc = 0x3168; return;
            }
            0x5FA5 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5FB8 => {
                g.tick(12); g.set_hl(0x5F73);
                g.tick(16); g.push16(0x5FBE); g.pc = 0x3168; return;
            }
            0x5FBE => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x60D4 => {
                g.tick(16); g.push16(0x60D7); g.pc = 0x60EA; return;
            }
            0x60D7 => {
                g.tick(16); g.push16(0x60DA); g.pc = 0x3C29; return;
            }
            0x60DA => {
                g.tick(12); g.set_hl(0x612D);
                g.tick(12); g.set_de(0x611B);
                g.tick(12); g.a = g.read8(0xD657);
                g.tick(16); g.push16(0x60E6); g.pc = 0x30FC; return;
            }
            0x60E6 => {
                g.tick(12); g.write8(0xD657, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x60EA => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x60F2;
                if g.should_yield() { return; }
                continue;
            }
            0x60F2 => {
                g.tick(12); g.set_hl(0x610E);
                g.tick(16); g.push16(0x60F8); g.pc = 0x5CDE; return;
            }
            0x60F8 => {
                g.tick(16); g.push16(0x60FB); g.pc = 0x6111; return;
            }
            0x60FB => {
                g.tick(12); g.a = g.read8(0xD835);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6101;
                if g.should_yield() { return; }
                continue;
            }
            0x6101 => {
                g.tick(8); g.a = 0x54;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0405);
                g.tick(8); g.a = 0x17;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x6111 => {
                g.tick(8); g.a = g.read8(0xFFE0);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6115;
                if g.should_yield() { return; }
                continue;
            }
            0x6115 => {
                g.tick(12); g.set_hl(0xD835);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6147 => {
                g.tick(12); g.set_hl(0x612D);
                g.tick(16); g.push16(0x614D); g.pc = 0x3168; return;
            }
            0x614D => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6151 => {
                g.tick(12); g.set_hl(0x6139);
                g.tick(16); g.push16(0x6157); g.pc = 0x3168; return;
            }
            0x6157 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x615B => {
                g.tick(12); g.a = g.read8(0xD837);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                g.tick(12); g.set_hl(0x6173);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6168;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6165;
                if g.should_yield() { return; }
                continue;
            }
            0x6165 => {
                g.tick(12); g.set_hl(0x616E);
                g.pc = 0x6168;
                if g.should_yield() { return; }
            }
            0x6168 => {
                g.tick(16); g.push16(0x616B); g.pc = 0x3C36; return;
            }
            0x616B => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6249 => {
                g.tick(16); g.push16(0x624C); g.pc = 0x625F; return;
            }
            0x624C => {
                g.tick(16); g.push16(0x624F); g.pc = 0x3C29; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_16_624f(g: &mut Gb) {
    loop {
        match g.pc {
            0x624F => {
                g.tick(12); g.set_hl(0x6332);
                g.tick(12); g.set_de(0x6295);
                g.tick(12); g.a = g.read8(0xD652);
                g.tick(16); g.push16(0x625B); g.pc = 0x30FC; return;
            }
            0x625B => {
                g.tick(12); g.write8(0xD652, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x625F => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6267;
                if g.should_yield() { return; }
                continue;
            }
            0x6267 => {
                g.tick(12); g.a = g.read8(0xD865);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6275;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x626E;
                if g.should_yield() { return; }
                continue;
            }
            0x626E => {
                g.tick(8); g.a = 0x31;
                g.tick(8); g.b = 0x32;
                g.tick(16);
                g.pc = 0x6279;
                if g.should_yield() { return; }
                continue;
            }
            0x6275 => {
                g.tick(8); g.a = 0x72;
                g.tick(8); g.b = 0x73;
                g.pc = 0x6279;
                if g.should_yield() { return; }
            }
            0x6279 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0602);
                g.tick(16); g.push16(0x6283); g.pc = 0x628B; return;
            }
            0x6283 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0603);
                g.pc = 0x628B;
                if g.should_yield() { return; }
            }
            0x628B => {
                g.tick(8); g.a = 0x17;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x6340 => {
                g.tick(12); g.set_hl(0x6332);
                g.tick(16); g.push16(0x6346); g.pc = 0x3168; return;
            }
            0x6346 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6439 => {
                g.tick(16); g.push16(0x643C); g.pc = 0x3C29; return;
            }
            0x643C => {
                g.tick(12); g.set_hl(0x644D);
                g.tick(12); g.a = g.read8(0xD64A);
                g.tick(16);
                g.pc = 0x3D93;
                return;
            }
            0x6450 => {
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4);
                g.pc = 0x6455;
                if g.should_yield() { return; }
            }
            0x6455 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6456 => {
                g.tick(16); g.push16(0x6459); g.pc = 0x3DDB; return;
            }
            0x6459 => {
                g.tick(12); g.a = g.read8(0xD357);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x55;
                g.tick(16); g.push16(0x6466); g.pc = 0x3EB4; return;
            }
            0x6466 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD357, g.a);
                g.tick(12); g.set_hl(0xD732);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xD64C);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.write8(0xD652, g.a);
                g.tick(12); g.write8(0xD64A, g.a);
                g.tick(12); g.set_hl(0xD862);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD64A, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD718, g.a);
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x7B91);
                g.tick(16); g.push16(0x6498); g.pc = 0x3E84; return;
            }
            0x6498 => {
                g.tick(8); g.b = 0x05;
                g.pc = 0x649A;
                if g.should_yield() { return; }
            }
            0x649A => {
                g.tick(8); g.c = 0x78;
                g.tick(16); g.push16(0x649F); g.pc = 0x372F; return;
            }
            0x649F => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x649A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x64A2;
                if g.should_yield() { return; }
                continue;
            }
            0x64A2 => {
                g.tick(16); g.push16(0x64A5); g.pc = 0x3852; return;
            }
            0x64A5 => {
                g.tick(16);
                g.pc = 0x1D10;
                return;
            }
            0x64A8 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(12); g.set_de(0x64C3);
                g.tick(16); g.push16(0x64B6); g.pc = 0x3509; return;
            }
            0x64B6 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(16); g.push16(0x64BD); g.pc = 0x3415; return;
            }
            0x64BD => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD64A, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x64C6 => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x64CB;
                if g.should_yield() { return; }
                continue;
            }
            0x64CB => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x64D7); g.pc = 0x353E; return;
            }
            0x64D7 => {
                g.tick(8); g.a = 0x08;
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(16); g.push16(0x64DE); g.pc = 0x3488; return;
            }
            0x64DE => {
                g.tick(16); g.push16(0x64E1); g.pc = 0x3DDB; return;
            }
            0x64E1 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x64F0); g.pc = 0x2817; return;
            }
            0x64F0 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.a = 0x09;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x64FF); g.pc = 0x3EB4; return;
            }
            0x64FF => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD64A, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x653A => {
                g.tick(12); g.set_hl(0x6552);
                g.pc = 0x653D;
                if g.should_yield() { return; }
            }
            0x653D => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6542;
                if g.should_yield() { return; }
                continue;
            }
            0x6542 => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16); g.push16(0x6547); g.pc = 0x3422; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_16_6547(g: &mut Gb) {
    loop {
        match g.pc {
            0x6547 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x653D;
                    return;
                }
                g.tick(8);
                g.pc = 0x654A;
                if g.should_yield() { return; }
                continue;
            }
            0x654A => {
                g.tick(8); g.b = 0x05;
                g.tick(12); g.set_hl(0x7DBB);
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

