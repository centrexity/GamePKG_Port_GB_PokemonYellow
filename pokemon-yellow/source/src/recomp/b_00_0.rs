// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x00 (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_00_0000(g: &mut Gb) {
    loop {
        match g.pc {
            0x0000 => {
                g.tick(8); g.push16(0x0001); g.pc = 0x0038; return;
            }
            0x0001 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x0006;
                if g.should_yield() { return; }
            }
            0x0006 => {
                g.tick(4);
                g.tick(4);
                g.pc = 0x0008;
                if g.should_yield() { return; }
            }
            0x0008 => {
                g.tick(8); g.push16(0x0009); g.pc = 0x0038; return;
            }
            0x0009 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x0010;
                if g.should_yield() { return; }
            }
            0x0010 => {
                g.tick(8); g.push16(0x0011); g.pc = 0x0038; return;
            }
            0x0011 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x0018;
                if g.should_yield() { return; }
            }
            0x0018 => {
                g.tick(8); g.push16(0x0019); g.pc = 0x0038; return;
            }
            0x0019 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x0020;
                if g.should_yield() { return; }
            }
            0x0020 => {
                g.tick(8); g.push16(0x0021); g.pc = 0x0038; return;
            }
            0x0021 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x0028;
                if g.should_yield() { return; }
            }
            0x0028 => {
                g.tick(8); g.push16(0x0029); g.pc = 0x0038; return;
            }
            0x0029 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x0030;
                if g.should_yield() { return; }
            }
            0x0030 => {
                g.tick(8); g.push16(0x0031); g.pc = 0x0038; return;
            }
            0x0031 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x0038;
                if g.should_yield() { return; }
            }
            0x0038 => {
                g.tick(8); g.push16(0x0039); g.pc = 0x0038; return;
            }
            0x0039 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x0040;
                if g.should_yield() { return; }
            }
            0x0040 => {
                g.tick(16);
                g.pc = 0x1DE5;
                return;
            }
            0x0048 => {
                g.tick(16);
                g.pc = 0x15AC;
                return;
            }
            0x0050 => {
                g.tick(16);
                g.pc = 0x216A;
                return;
            }
            0x0058 => {
                g.tick(16);
                g.pc = 0x1F79;
                return;
            }
            0x0060 => {
                g.tick(8); g.ime = true; g.ime_delay = 0; g.pc = g.pop16(); return;
            }
            0x0061 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF0F, g.a);
                g.tick(8); g.a = g.read8(0xFFFF);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8);
                g.a = g.a & 0xFE;
                g.tick(8); g.write8(0xFFFF, g.a);
                g.pc = 0x006B;
                if g.should_yield() { return; }
            }
            0x006B => {
                g.tick(8); g.a = g.read8(0xFF44);
                g.tick(8); g.alu_cp(0x91);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x006B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0071;
                if g.should_yield() { return; }
                continue;
            }
            0x0071 => {
                g.tick(8); g.a = g.read8(0xFF40);
                g.tick(8); g.alu_and(0x7F);
                g.tick(8); g.write8(0xFF40, g.a);
                g.pc = 0x0077;
                if g.should_yield() { return; }
            }
            0x0077 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.write8(0xFFFF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x007B => {
                g.tick(8); g.a = g.read8(0xFF40);
                g.tick(8);
                g.a = g.a | 0x80;
                g.tick(8); g.write8(0xFF40, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0082 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xC300);
                g.tick(8); g.b = 0xA0;
                g.pc = 0x0088;
                if g.should_yield() { return; }
            }
            0x0088 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0088;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x008C;
                if g.should_yield() { return; }
                continue;
            }
            0x008C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x008D => {
                g.tick(8); g.a = 0xA0;
                g.tick(12); g.set_hl(0xC300);
                g.tick(12); g.set_de(0x0004);
                g.tick(8); g.b = 0x28;
                g.pc = 0x0097;
                if g.should_yield() { return; }
            }
            0x0097 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0097;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x009C;
                if g.should_yield() { return; }
                continue;
            }
            0x009C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x009D => {
                g.tick(12); g.write8(0xD122, g.a);
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD122);
                g.tick(16); g.push16(0x00A9); g.pc = 0x3E7E; return;
            }
            0x00A9 => {
                g.tick(16); g.push16(0x00AC); g.pc = 0x00B1; return;
            }
            0x00AC => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x00B0); g.pc = 0x3E7E; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_00b0(g: &mut Gb) {
    loop {
        match g.pc {
            0x00B0 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x00B1 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x00C1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x00B5;
                if g.should_yield() { return; }
                continue;
            }
            0x00B5 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x00BA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x00B9;
                if g.should_yield() { return; }
                continue;
            }
            0x00B9 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.pc = 0x00BA;
                if g.should_yield() { return; }
            }
            0x00BA => {
                g.tick(16); g.push16(0x00BD); g.pc = 0x00C1; return;
            }
            0x00BD => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x00BA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x00C0;
                if g.should_yield() { return; }
                continue;
            }
            0x00C0 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x00C1 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x00C1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x00C7;
                if g.should_yield() { return; }
                continue;
            }
            0x00C7 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x00C8 => {
                g.tick(8); g.a = g.read8(0xFF40);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x15FE;
                    return;
                }
                g.tick(12);
                g.pc = 0x00CF;
                if g.should_yield() { return; }
                continue;
            }
            0x00CF => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8);
                let v_r = g.cb_swap(g.c); g.c = v_r;
                g.tick(8); g.a = 0x0F;
                g.tick(4); let v_t = g.c; g.alu_and(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0xF0;
                g.tick(4); let v_t = g.c; g.alu_and(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16);
                g.pc = 0x009D;
                return;
            }
            0x00E3 => {
                g.tick(8); g.a = g.read8(0xFF40);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x1636;
                    return;
                }
                g.tick(12);
                g.pc = 0x00EA;
                if g.should_yield() { return; }
                continue;
            }
            0x00EA => {
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8); g.h = 0x00;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16);
                g.pc = 0x15D4;
                return;
            }
            0x0100 => {
                g.tick(4);
                g.tick(16);
                g.pc = 0x01AB;
                return;
            }
            0x0150 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x0157); g.pc = 0x3E7E; return;
            }
            0x0157 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x015B;
                if g.should_yield() { return; }
            }
            0x015B => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.a = 0x03;
                g.pc = 0x015F;
                if g.should_yield() { return; }
            }
            0x015F => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x015F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0162;
                if g.should_yield() { return; }
                continue;
            }
            0x0162 => {
                g.tick(16); g.push16(0x0165); g.pc = 0x0199; return;
            }
            0x0165 => {
                g.tick(16); g.push16(0x0168); g.pc = 0x01A5; return;
            }
            0x0168 => {
                g.tick(16); g.push16(0x016B); g.pc = 0x0199; return;
            }
            0x016B => {
                g.tick(16); g.push16(0x016E); g.pc = 0x01A5; return;
            }
            0x016E => {
                g.tick(16); g.push16(0x0171); g.pc = 0x0199; return;
            }
            0x0171 => {
                g.tick(16); g.push16(0x0174); g.pc = 0x01A5; return;
            }
            0x0174 => {
                g.tick(16); g.push16(0x0177); g.pc = 0x0199; return;
            }
            0x0177 => {
                g.tick(16); g.push16(0x017A); g.pc = 0x01A5; return;
            }
            0x017A => {
                g.tick(16); g.push16(0x017D); g.pc = 0x0199; return;
            }
            0x017D => {
                g.tick(16); g.push16(0x0180); g.pc = 0x01A5; return;
            }
            0x0180 => {
                g.tick(16); g.push16(0x0183); g.pc = 0x0199; return;
            }
            0x0183 => {
                g.tick(16); g.push16(0x0186); g.pc = 0x01A5; return;
            }
            0x0186 => {
                g.tick(16); g.push16(0x0189); g.pc = 0x0199; return;
            }
            0x0189 => {
                g.tick(16); g.push16(0x018C); g.pc = 0x01A5; return;
            }
            0x018C => {
                g.tick(16); g.push16(0x018F); g.pc = 0x0199; return;
            }
            0x018F => {
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x015B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0194;
                if g.should_yield() { return; }
                continue;
            }
            0x0194 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x0198); g.pc = 0x3E7E; return;
            }
            0x0198 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_0199(g: &mut Gb) {
    loop {
        match g.pc {
            0x0199 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_and(0x80);
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF1C, g.a);
                g.tick(8);
                let v_r = g.cb_sla(g.d); g.d = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x01A5 => {
                g.tick(8); g.a = 0x03;
                g.pc = 0x01A7;
                if g.should_yield() { return; }
            }
            0x01A7 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x01A7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x01AA;
                if g.should_yield() { return; }
                continue;
            }
            0x01AA => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x01AB => {
                g.tick(8); g.alu_cp(0x11);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x01B2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x01AF;
                if g.should_yield() { return; }
                continue;
            }
            0x01AF => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12);
                g.pc = 0x01B4;
                if g.should_yield() { return; }
                continue;
            }
            0x01B2 => {
                g.tick(8); g.a = 0x01;
                g.pc = 0x01B4;
                if g.should_yield() { return; }
            }
            0x01B4 => {
                g.tick(8); g.write8(0xFFFE, g.a);
                g.tick(16);
                g.pc = 0x1D10;
                return;
            }
            0x01B9 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x03;
                g.tick(16); g.push16(0x01C1); g.pc = 0x3E7E; return;
            }
            0x01C1 => {
                g.tick(16); g.push16(0x01C4); g.pc = 0x402D; return;
            }
            0x01C4 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16);
                g.pc = 0x3E7E;
                return;
            }
            0x01C8 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x03;
                g.tick(16); g.push16(0x01D0); g.pc = 0x3E7E; return;
            }
            0x01D0 => {
                g.tick(16); g.push16(0x01D3); g.pc = 0x4000; return;
            }
            0x01D3 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16);
                g.pc = 0x3E7E;
                return;
            }
            0x01D7 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(16); g.push16(0x01DF); g.pc = 0x0ECB; return;
            }
            0x01DF => {
                g.tick(8); g.b = 0x03;
                g.tick(12); g.set_hl(0x407C);
                g.tick(16); g.push16(0x01E7); g.pc = 0x3E84; return;
            }
            0x01E7 => {
                g.tick(12); g.set_hl(0xD72B);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x01F3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x01EE;
                if g.should_yield() { return; }
                continue;
            }
            0x01EE => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD13B, g.a);
                g.pc = 0x01F3;
                if g.should_yield() { return; }
            }
            0x01F3 => {
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x01FD); g.pc = 0x0FD0; return;
                }
                g.tick(12);
                g.pc = 0x01FD;
                if g.should_yield() { return; }
                continue;
            }
            0x01FD => {
                if !g.flag_z() {
                    g.tick(16); g.push16(0x0200); g.pc = 0x0750; return;
                }
                g.tick(12);
                g.pc = 0x0200;
                if g.should_yield() { return; }
                continue;
            }
            0x01FF => {
                g.tick(4); g.op_rlca();
                g.pc = 0x0200;
                if g.should_yield() { return; }
            }
            0x0200 => {
                g.tick(12); g.set_hl(0xD731);
                g.pc = 0x0203;
                if g.should_yield() { return; }
            }
            0x0201 => {
                g.tick(12); g.sp = 0x7ED7;
                g.pc = 0x0204;
                if g.should_yield() { return; }
            }
            0x0202 => {
                g.tick(8); g.push16(0x0203); g.pc = 0x0010; return;
            }
            0x0203 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.pc = 0x0204;
                if g.should_yield() { return; }
            }
            0x0204 => {
                g.tick(8); g.alu_and(0x18);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x021D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0208;
                if g.should_yield() { return; }
                continue;
            }
            0x0208 => {
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x4567);
                g.tick(16); g.push16(0x0210); g.pc = 0x3E84; return;
            }
            0x0210 => {
                g.tick(16); g.push16(0x0213); g.pc = 0x231C; return;
            }
            0x0213 => {
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xF7; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xEF; g.write8(g.hl(), v_t);
                g.pc = 0x021D;
                if g.should_yield() { return; }
            }
            0x021D => {
                g.tick(16); g.push16(0x0220); g.pc = 0x342A; return;
            }
            0x0220 => {
                g.tick(8); g.b = 0x03;
                g.tick(12); g.set_hl(0x40D2);
                g.tick(16); g.push16(0x0228); g.pc = 0x3E84; return;
            }
            0x0228 => {
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(4, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xEF; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x0237); g.pc = 0x231C; return;
            }
            0x0237 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.pc = 0x023E;
                if g.should_yield() { return; }
            }
            0x023E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.pc = 0x0242;
                if g.should_yield() { return; }
            }
            0x0242 => {
                g.tick(16); g.push16(0x0245); g.pc = 0x1E64; return;
            }
            0x0245 => {
                g.tick(16); g.push16(0x0248); g.pc = 0x1E64; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_0248(g: &mut Gb) {
    loop {
        match g.pc {
            0x0248 => {
                g.tick(16); g.push16(0x024B); g.pc = 0x342A; return;
            }
            0x024B => {
                g.tick(16); g.push16(0x024E); g.pc = 0x1E6F; return;
            }
            0x024E => {
                g.tick(16); g.push16(0x0251); g.pc = 0x0FE1; return;
            }
            0x0251 => {
                g.tick(12); g.a = g.read8(0xCFC4);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.pc = 0x0255;
                if g.should_yield() { return; }
            }
            0x0252 => {
                if !g.flag_z() {
                    g.tick(16); g.push16(0x0255); g.pc = 0xA7CF; return;
                }
                g.tick(12);
                g.pc = 0x0255;
                if g.should_yield() { return; }
                continue;
            }
            0x0255 => {
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x03C3;
                    return;
                }
                g.tick(12);
                g.pc = 0x0258;
                if g.should_yield() { return; }
                continue;
            }
            0x0258 => {
                g.tick(16); g.push16(0x025B); g.pc = 0x0C51; return;
            }
            0x025B => {
                g.tick(8); g.b = 0x07;
                g.tick(12); g.set_hl(0x6321);
                g.tick(16); g.push16(0x0263); g.pc = 0x3E84; return;
            }
            0x0263 => {
                g.tick(12); g.a = g.read8(0xDA45);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.pc = 0x0267;
                if g.should_yield() { return; }
            }
            0x0267 => {
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x054A;
                    return;
                }
                g.tick(12);
                g.pc = 0x026A;
                if g.should_yield() { return; }
                continue;
            }
            0x026A => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(3, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xF7; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x054A;
                    return;
                }
                g.tick(12);
                g.pc = 0x0274;
                if g.should_yield() { return; }
                continue;
            }
            0x0274 => {
                g.tick(12); g.a = g.read8(0xD731);
                g.tick(8); g.alu_and(0x18);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x0794;
                    return;
                }
                g.tick(12);
                g.pc = 0x027C;
                if g.should_yield() { return; }
                continue;
            }
            0x027C => {
                g.tick(12); g.a = g.read8(0xD058);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x040B;
                    return;
                }
                g.tick(12);
                g.pc = 0x0283;
                if g.should_yield() { return; }
                continue;
            }
            0x0283 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x028E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x028A;
                if g.should_yield() { return; }
                continue;
            }
            0x028A => {
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(12);
                g.pc = 0x0290;
                if g.should_yield() { return; }
                continue;
            }
            0x028E => {
                g.tick(8); g.a = g.read8(0xFFB3);
                g.pc = 0x0290;
                if g.should_yield() { return; }
            }
            0x0290 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x029A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0294;
                if g.should_yield() { return; }
                continue;
            }
            0x0294 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16);
                g.pc = 0x02C5;
                if g.should_yield() { return; }
                continue;
            }
            0x029A => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x0319;
                    return;
                }
                g.tick(12);
                g.pc = 0x029F;
                if g.should_yield() { return; }
                continue;
            }
            0x029F => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x02F8;
                    return;
                }
                g.tick(12);
                g.pc = 0x02A7;
                if g.should_yield() { return; }
                continue;
            }
            0x02A7 => {
                g.tick(16); g.push16(0x02AA); g.pc = 0x309D; return;
            }
            0x02AA => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x02EE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x02AC;
                if g.should_yield() { return; }
                continue;
            }
            0x02AC => {
                g.tick(16); g.push16(0x02AF); g.pc = 0x3EF9; return;
            }
            0x02AF => {
                g.tick(8); g.a = g.read8(0xFFEB);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x0242;
                    return;
                }
                g.tick(12);
                g.pc = 0x02B5;
                if g.should_yield() { return; }
                continue;
            }
            0x02B5 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD435, g.a);
                g.tick(16); g.push16(0x02BC); g.pc = 0x095E; return;
            }
            0x02BC => {
                g.tick(16); g.push16(0x02BF); g.pc = 0x0FFE; return;
            }
            0x02BF => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x0242;
                    return;
                }
                g.tick(12);
                g.pc = 0x02C5;
                if g.should_yield() { return; }
                continue;
            }
            0x02C5 => {
                g.tick(8); g.a = 0x35;
                g.tick(16); g.push16(0x02CA); g.pc = 0x3EB4; return;
            }
            0x02CA => {
                g.tick(16); g.push16(0x02CD); g.pc = 0x231C; return;
            }
            0x02CD => {
                g.tick(12); g.a = g.read8(0xCD60);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x02EE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x02D4;
                if g.should_yield() { return; }
                continue;
            }
            0x02D4 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x02EE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x02D8;
                if g.should_yield() { return; }
                continue;
            }
            0x02D8 => {
                g.tick(12); g.a = g.read8(0xC45C);
                g.tick(12); g.write8(0xCF0E, g.a);
                g.tick(16); g.push16(0x02E1); g.pc = 0x2817; return;
            }
            0x02E1 => {
                g.tick(12); g.a = g.read8(0xCC47);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x02EE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x02E7;
                if g.should_yield() { return; }
                continue;
            }
            0x02E7 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC47, g.a);
                g.tick(16);
                g.pc = 0x01D7;
                return;
            }
            0x02EE => {
                g.tick(12); g.a = g.read8(0xD058);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x040B;
                    return;
                }
                g.tick(12);
                g.pc = 0x02F5;
                if g.should_yield() { return; }
                continue;
            }
            0x02F5 => {
                g.tick(16);
                g.pc = 0x0242;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_02f8(g: &mut Gb) {
    loop {
        match g.pc {
            0x02F8 => {
                g.tick(16); g.push16(0x02FB); g.pc = 0x231C; return;
            }
            0x02FB => {
                g.tick(12); g.set_hl(0xCD60);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFB; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD434, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC4B, g.a);
                g.tick(12); g.a = g.read8(0xD527);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0316;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x030F;
                if g.should_yield() { return; }
                continue;
            }
            0x030F => {
                g.tick(12); g.write8(0xD528, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD527, g.a);
                g.pc = 0x0316;
                if g.should_yield() { return; }
            }
            0x0316 => {
                g.tick(16);
                g.pc = 0x0242;
                return;
            }
            0x0319 => {
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0328;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x031F;
                if g.should_yield() { return; }
                continue;
            }
            0x031F => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xC103, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(12);
                g.pc = 0x034D;
                if g.should_yield() { return; }
                continue;
            }
            0x0328 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0335;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x032C;
                if g.should_yield() { return; }
                continue;
            }
            0x032C => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xC103, g.a);
                g.tick(8); g.a = 0x08;
                g.tick(12);
                g.pc = 0x034D;
                if g.should_yield() { return; }
                continue;
            }
            0x0335 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0342;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0339;
                if g.should_yield() { return; }
                continue;
            }
            0x0339 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xC105, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12);
                g.pc = 0x034D;
                if g.should_yield() { return; }
                continue;
            }
            0x0342 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x02F8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0346;
                if g.should_yield() { return; }
                continue;
            }
            0x0346 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xC105, g.a);
                g.tick(8); g.a = 0x01;
                g.pc = 0x034D;
                if g.should_yield() { return; }
            }
            0x034D => {
                g.tick(12); g.write8(0xD529, g.a);
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0384;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0357;
                if g.should_yield() { return; }
                continue;
            }
            0x0357 => {
                g.tick(12); g.a = g.read8(0xCC4B);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0384;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x035D;
                if g.should_yield() { return; }
                continue;
            }
            0x035D => {
                g.tick(12); g.a = g.read8(0xD529);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD528);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0384;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0367;
                if g.should_yield() { return; }
                continue;
            }
            0x0366 => {
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.pc = 0x0367;
                if g.should_yield() { return; }
            }
            0x0367 => {
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xD434, g.a);
                g.tick(12); g.set_hl(0xCD60);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC4B, g.a);
                g.tick(12); g.a = g.read8(0xD529);
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(16); g.push16(0x037E); g.pc = 0x0480; return;
            }
            0x037E => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x0416;
                    return;
                }
                g.tick(12);
                g.pc = 0x0381;
                if g.should_yield() { return; }
                continue;
            }
            0x0381 => {
                g.tick(16);
                g.pc = 0x0242;
                return;
            }
            0x0384 => {
                g.tick(12); g.a = g.read8(0xD529);
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(16); g.push16(0x038D); g.pc = 0x231C; return;
            }
            0x038D => {
                g.tick(12); g.a = g.read8(0xD6FF);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x03AE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0394;
                if g.should_yield() { return; }
                continue;
            }
            0x0394 => {
                g.tick(16); g.push16(0x0397); g.pc = 0x0A1C; return;
            }
            0x0397 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x03B4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0399;
                if g.should_yield() { return; }
                continue;
            }
            0x0399 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD735);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(2, v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x0242;
                    return;
                }
                g.tick(12);
                g.pc = 0x03A3;
                if g.should_yield() { return; }
                continue;
            }
            0x03A3 => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x03A7); g.pc = 0x071A; return;
            }
            0x03A7 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x051A;
                    return;
                }
                g.tick(12);
                g.pc = 0x03AB;
                if g.should_yield() { return; }
                continue;
            }
            0x03AB => {
                g.tick(16);
                g.pc = 0x0242;
                return;
            }
            0x03AE => {
                g.tick(16); g.push16(0x03B1); g.pc = 0x0CCA; return;
            }
            0x03B0 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.pc = 0x03B1;
                if g.should_yield() { return; }
            }
            0x03B1 => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x0242;
                    return;
                }
                g.tick(12);
                g.pc = 0x03B4;
                if g.should_yield() { return; }
                continue;
            }
            0x03B4 => {
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xCFC4, g.a);
                g.tick(12); g.set_hl(0x4C08);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x03C1); g.pc = 0x3E84; return;
            }
            0x03C1 => {
                g.tick(12);
                g.pc = 0x03C9;
                if g.should_yield() { return; }
                continue;
            }
            0x03C3 => {
                g.tick(16); g.push16(0x03C6); g.pc = 0x0FF0; return;
            }
            0x03C6 => {
                g.tick(16); g.push16(0x03C9); g.pc = 0x231C; return;
            }
            0x03C9 => {
                g.tick(12); g.set_hl(0xCD60);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFB; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD434, g.a);
                g.tick(16); g.push16(0x03D5); g.pc = 0x049D; return;
            }
            0x03D5 => {
                g.tick(16); g.push16(0x03D8); g.pc = 0x0B7F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_03d8(g: &mut Gb) {
    loop {
        match g.pc {
            0x03D8 => {
                g.tick(12); g.a = g.read8(0xCFC4);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x05DB;
                    return;
                }
                g.tick(12);
                g.pc = 0x03DF;
                if g.should_yield() { return; }
                continue;
            }
            0x03DF => {
                g.tick(16); g.push16(0x03E2); g.pc = 0x0457; return;
            }
            0x03E2 => {
                g.tick(12); g.a = g.read8(0xD78F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x03F8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x03E9;
                if g.should_yield() { return; }
                continue;
            }
            0x03E9 => {
                g.tick(8); g.b = 0x07;
                g.tick(12); g.set_hl(0x6330);
                g.tick(16); g.push16(0x03F1); g.pc = 0x3E84; return;
            }
            0x03F1 => {
                g.tick(12); g.a = g.read8(0xDA45);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x054A;
                    return;
                }
                g.tick(12);
                g.pc = 0x03F8;
                if g.should_yield() { return; }
                continue;
            }
            0x03F8 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x04BD;
                    return;
                }
                g.tick(12);
                g.pc = 0x03FF;
                if g.should_yield() { return; }
                continue;
            }
            0x03FF => {
                g.tick(8); g.a = 0x13;
                g.tick(16); g.push16(0x0404); g.pc = 0x3EB4; return;
            }
            0x0404 => {
                g.tick(12); g.a = g.read8(0xD12C);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x0762;
                    return;
                }
                g.tick(12);
                g.pc = 0x040B;
                if g.should_yield() { return; }
                continue;
            }
            0x0406 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x0762;
                    return;
                }
                g.tick(12);
                g.pc = 0x040B;
                if g.should_yield() { return; }
                continue;
            }
            0x040B => {
                g.tick(16); g.push16(0x040E); g.pc = 0x0480; return;
            }
            0x040E => {
                g.tick(12); g.set_hl(0xD735);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFB; g.write8(g.hl(), v_t);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x04BD;
                    return;
                }
                g.tick(12);
                g.pc = 0x0416;
                if g.should_yield() { return; }
                continue;
            }
            0x0416 => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD732);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xF7; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x0428;
                if g.should_yield() { return; }
            }
            0x0428 => {
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0xA6);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0436;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0431;
                if g.should_yield() { return; }
                continue;
            }
            0x0431 => {
                g.tick(12); g.set_hl(0xD79A);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.pc = 0x0436;
                if g.should_yield() { return; }
            }
            0x0436 => {
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD35D);
                g.pc = 0x043E;
                if g.should_yield() { return; }
            }
            0x043E => {
                g.tick(8); g.alu_cp(0x28);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x044F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x0443;
                if g.should_yield() { return; }
                continue;
            }
            0x0443 => {
                g.tick(12); g.set_hl(0x4AE8);
                g.tick(8); g.b = 0x0F;
                g.tick(16); g.push16(0x044B); g.pc = 0x3E84; return;
            }
            0x044B => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0475;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x044F;
                if g.should_yield() { return; }
                continue;
            }
            0x044F => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x0454); g.pc = 0x372F; return;
            }
            0x0454 => {
                g.tick(16);
                g.pc = 0x01D7;
                return;
            }
            0x0457 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0474;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x045E;
                if g.should_yield() { return; }
                continue;
            }
            0x045E => {
                g.tick(12); g.set_hl(0xD13A);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(12); g.a = g.read8(0xD72B);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0474;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0469;
                if g.should_yield() { return; }
                continue;
            }
            0x0469 => {
                g.tick(12); g.set_hl(0xD13B);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0474;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x046F;
                if g.should_yield() { return; }
                continue;
            }
            0x046F => {
                g.tick(12); g.set_hl(0xD72B);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.pc = 0x0474;
                if g.should_yield() { return; }
            }
            0x0474 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0475 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xD056, g.a);
                g.tick(16); g.push16(0x047D); g.pc = 0x0D2C; return;
            }
            0x047D => {
                g.tick(16);
                g.pc = 0x0762;
                return;
            }
            0x0480 => {
                g.tick(12); g.a = g.read8(0xD72C);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x049B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0487;
                if g.should_yield() { return; }
                continue;
            }
            0x0487 => {
                g.tick(16); g.push16(0x048A); g.pc = 0x309D; return;
            }
            0x048A => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x049B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x048C;
                if g.should_yield() { return; }
                continue;
            }
            0x048C => {
                g.tick(12); g.a = g.read8(0xD72D);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x049B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0493;
                if g.should_yield() { return; }
                continue;
            }
            0x0493 => {
                g.tick(8); g.b = 0x3D;
                g.tick(12); g.set_hl(0x5FF2);
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x049B => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x049D => {
                g.tick(12); g.a = g.read8(0xD6FF);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x04A2;
                if g.should_yield() { return; }
                continue;
            }
            0x04A2 => {
                g.tick(12); g.a = g.read8(0xD735);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x04A8;
                if g.should_yield() { return; }
                continue;
            }
            0x04A8 => {
                g.tick(12); g.a = g.read8(0xCC57);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x04AD;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_04ad(g: &mut Gb) {
    loop {
        match g.pc {
            0x04AD => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x1C);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x04B9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x04B4;
                if g.should_yield() { return; }
                continue;
            }
            0x04B4 => {
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(8); g.alu_and(0x70);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x04B9;
                if g.should_yield() { return; }
                continue;
            }
            0x04B9 => {
                g.tick(16); g.push16(0x04BC); g.pc = 0x0B7F; return;
            }
            0x04BC => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x04BD => {
                g.tick(12); g.a = g.read8(0xD3AD);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x05DB;
                    return;
                }
                g.tick(12);
                g.pc = 0x04C4;
                if g.should_yield() { return; }
                continue;
            }
            0x04C4 => {
                g.tick(8); g.b = 0x00;
                g.tick(12); g.a = g.read8(0xD3AD);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0xD3AE);
                g.pc = 0x04D5;
                if g.should_yield() { return; }
            }
            0x04D5 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x050F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x04D9;
                if g.should_yield() { return; }
                continue;
            }
            0x04D9 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0510;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x04DD;
                if g.should_yield() { return; }
                continue;
            }
            0x04DD => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xD735);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(8); g.b = 0x03;
                g.tick(12); g.set_hl(0x41E6);
                g.tick(16); g.push16(0x04EC); g.pc = 0x3E84; return;
            }
            0x04EC => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x0543;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x04F0;
                if g.should_yield() { return; }
                continue;
            }
            0x04F0 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x04F5); g.pc = 0x071A; return;
            }
            0x04F5 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x0510;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x04F9;
                if g.should_yield() { return; }
                continue;
            }
            0x04F9 => {
                g.tick(12); g.a = g.read8(0xD732);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0543;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0500;
                if g.should_yield() { return; }
                continue;
            }
            0x0500 => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x0505); g.pc = 0x01B9; return;
            }
            0x0505 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.pc = 0x0507;
                if g.should_yield() { return; }
            }
            0x0507 => {
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(8); g.alu_and(0xF0);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0510;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x050D;
                if g.should_yield() { return; }
                continue;
            }
            0x050D => {
                g.tick(12);
                g.pc = 0x0543;
                if g.should_yield() { return; }
                continue;
            }
            0x050F => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x0510;
                if g.should_yield() { return; }
            }
            0x0510 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x04D5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x0517;
                if g.should_yield() { return; }
                continue;
            }
            0x0516 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.pc = 0x0517;
                if g.should_yield() { return; }
            }
            0x0517 => {
                g.tick(16);
                g.pc = 0x05DB;
                return;
            }
            0x051A => {
                g.tick(12); g.a = g.read8(0xD3AD);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0xD3AE);
                g.pc = 0x0521;
                if g.should_yield() { return; }
            }
            0x0521 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x053A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0529;
                if g.should_yield() { return; }
                continue;
            }
            0x0529 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x053B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0531;
                if g.should_yield() { return; }
                continue;
            }
            0x0531 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD42E, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(12);
                g.pc = 0x054A;
                if g.should_yield() { return; }
                continue;
            }
            0x053A => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x053B;
                if g.should_yield() { return; }
            }
            0x053B => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0521;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0540;
                if g.should_yield() { return; }
                continue;
            }
            0x0540 => {
                g.tick(16);
                g.pc = 0x0242;
                return;
            }
            0x0543 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD42E, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF8B, g.a);
                g.pc = 0x054A;
                if g.should_yield() { return; }
            }
            0x054A => {
                g.tick(12); g.a = g.read8(0xD3AD);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(12); g.write8(0xD73A, g.a);
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(12); g.write8(0xD73B, g.a);
                g.tick(16); g.push16(0x055A); g.pc = 0x0712; return;
            }
            0x055A => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0586;
                    return;
                }
                g.tick(8);
                g.pc = 0x055C;
                if g.should_yield() { return; }
                continue;
            }
            0x055C => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(12); g.write8(0xD364, g.a);
                g.tick(12); g.a = g.read8(0xD368);
                g.tick(12); g.write8(0xD365, g.a);
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(12); g.write8(0xD35D, g.a);
                g.tick(8); g.alu_cp(0x52);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0579;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0571;
                if g.should_yield() { return; }
                continue;
            }
            0x0571 => {
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xD35C, g.a);
                g.tick(16); g.push16(0x0579); g.pc = 0x1EB6; return;
            }
            0x0579 => {
                g.tick(12); g.set_hl(0x45FA);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x0581); g.pc = 0x3E84; return;
            }
            0x0581 => {
                g.tick(16); g.push16(0x0584); g.pc = 0x06EF; return;
            }
            0x0584 => {
                g.tick(12);
                g.pc = 0x05D0;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_0586(g: &mut Gb) {
    loop {
        match g.pc {
            0x0586 => {
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x05BB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x058C;
                if g.should_yield() { return; }
                continue;
            }
            0x058C => {
                g.tick(12); g.write8(0xD35D, g.a);
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x47E7);
                g.tick(16); g.push16(0x0597); g.pc = 0x3E84; return;
            }
            0x0597 => {
                g.tick(12); g.a = g.read8(0xCD5B);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x05A7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x059D;
                if g.should_yield() { return; }
                continue;
            }
            0x059D => {
                g.tick(16); g.push16(0x05A0); g.pc = 0x07BC; return;
            }
            0x05A0 => {
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x05AA;
                if g.should_yield() { return; }
                continue;
            }
            0x05A7 => {
                g.tick(16); g.push16(0x05AA); g.pc = 0x06EF; return;
            }
            0x05AA => {
                g.tick(12); g.set_hl(0xD735);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x465B);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x05B9); g.pc = 0x3E84; return;
            }
            0x05B9 => {
                g.tick(12);
                g.pc = 0x05D0;
                if g.should_yield() { return; }
                continue;
            }
            0x05BB => {
                g.tick(12); g.set_hl(0x469A);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x05C3); g.pc = 0x3E84; return;
            }
            0x05C3 => {
                g.tick(12); g.a = g.read8(0xD364);
                g.tick(12); g.write8(0xD35D, g.a);
                g.tick(16); g.push16(0x05CC); g.pc = 0x06EF; return;
            }
            0x05CC => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD35C, g.a);
                g.pc = 0x05D0;
                if g.should_yield() { return; }
            }
            0x05D0 => {
                g.tick(12); g.set_hl(0xD735);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x05D8); g.pc = 0x0FC3; return;
            }
            0x05D8 => {
                g.tick(16);
                g.pc = 0x01D7;
                return;
            }
            0x05DB => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x061F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x05E2;
                if g.should_yield() { return; }
                continue;
            }
            0x05E2 => {
                g.tick(12); g.a = g.read8(0xD386);
                g.tick(12); g.write8(0xD35D, g.a);
                g.tick(12); g.a = g.read8(0xD38E);
                g.tick(12); g.write8(0xD361, g.a);
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xD38D);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.write8(0xD360, g.a);
                g.tick(12); g.a = g.read8(0xD38F);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.pc = 0x05FE;
                if g.should_yield() { return; }
            }
            0x05FE => {
                g.tick(12); g.a = g.read8(0xD390);
                g.pc = 0x0601;
                if g.should_yield() { return; }
            }
            0x0601 => {
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.c); g.c = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0614;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0606;
                if g.should_yield() { return; }
                continue;
            }
            0x0606 => {
                g.tick(12); g.a = g.read8(0xD38C);
                g.tick(8); g.alu_add(0x06);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.pc = 0x0611;
                if g.should_yield() { return; }
            }
            0x060A => {
                g.tick(8); g.b = 0x5F;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.pc = 0x0611;
                if g.should_yield() { return; }
            }
            0x0611 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0606;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0614;
                if g.should_yield() { return; }
                continue;
            }
            0x0614 => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD35E, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD35F, g.a);
                g.tick(16);
                g.pc = 0x06CE;
                if g.should_yield() { return; }
                continue;
            }
            0x061F => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD524);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0663;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0626;
                if g.should_yield() { return; }
                continue;
            }
            0x0626 => {
                g.tick(12); g.a = g.read8(0xD391);
                g.tick(12); g.write8(0xD35D, g.a);
                g.tick(12); g.a = g.read8(0xD399);
                g.tick(12); g.write8(0xD361, g.a);
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xD398);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.write8(0xD360, g.a);
                g.tick(12); g.a = g.read8(0xD39A);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD39B);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.c); g.c = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0658;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x064A;
                if g.should_yield() { return; }
                continue;
            }
            0x064A => {
                g.tick(12); g.a = g.read8(0xD397);
                g.tick(8); g.alu_add(0x06);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x064A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0658;
                if g.should_yield() { return; }
                continue;
            }
            0x0658 => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD35E, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD35F, g.a);
                g.tick(16);
                g.pc = 0x06CE;
                if g.should_yield() { return; }
                continue;
            }
            0x0663 => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x069A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x066A;
                if g.should_yield() { return; }
                continue;
            }
            0x066A => {
                g.tick(12); g.a = g.read8(0xD370);
                g.tick(12); g.write8(0xD35D, g.a);
                g.tick(12); g.a = g.read8(0xD377);
                g.tick(12); g.write8(0xD360, g.a);
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xD378);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.write8(0xD361, g.a);
                g.tick(12); g.a = g.read8(0xD379);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD37A);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8);
                let v_r = g.cb_srl(g.c); g.c = v_r;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD35E, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD35F, g.a);
                g.tick(16);
                g.pc = 0x06CE;
                if g.should_yield() { return; }
                continue;
            }
            0x069A => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD523);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x06EC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x06A1;
                if g.should_yield() { return; }
                continue;
            }
            0x06A1 => {
                g.tick(12); g.a = g.read8(0xD37B);
                g.tick(12); g.write8(0xD35D, g.a);
                g.tick(12); g.a = g.read8(0xD382);
                g.tick(12); g.write8(0xD360, g.a);
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xD383);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.write8(0xD361, g.a);
                g.tick(12); g.a = g.read8(0xD384);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD385);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8);
                let v_r = g.cb_srl(g.c); g.c = v_r;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD35E, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD35F, g.a);
                g.pc = 0x06CE;
                if g.should_yield() { return; }
            }
            0x06CE => {
                g.tick(12); g.set_hl(0xD42F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x10; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD430, g.a);
                g.tick(16); g.push16(0x06DB); g.pc = 0x0DAB; return;
            }
            0x06DB => {
                g.tick(16); g.push16(0x06DE); g.pc = 0x2176; return;
            }
            0x06DE => {
                g.tick(8); g.b = 0x09;
                g.tick(16); g.push16(0x06E3); g.pc = 0x3E05; return;
            }
            0x06E3 => {
                g.tick(16); g.push16(0x06E6); g.pc = 0x3DBA; return;
            }
            0x06E6 => {
                g.tick(16); g.push16(0x06E9); g.pc = 0x083C; return;
            }
            0x06E9 => {
                g.tick(16);
                g.pc = 0x0245;
                return;
            }
            0x06EC => {
                g.tick(16);
                g.pc = 0x0242;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

