// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x01 (part 5).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_01_7092(g: &mut Gb) {
    loop {
        match g.pc {
            0x7092 => {
                g.tick(16); g.push16(0x7095); g.pc = 0x1E64; return;
            }
            0x7095 => {
                g.tick(16); g.push16(0x7098); g.pc = 0x2149; return;
            }
            0x7098 => {
                g.tick(8); g.c = 0x32;
                g.tick(16); g.push16(0x709D); g.pc = 0x372F; return;
            }
            0x709D => {
                g.tick(12); g.set_hl(0x7192);
                g.tick(16); g.push16(0x70A3); g.pc = 0x3C36; return;
            }
            0x70A3 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC34, g.a);
                g.tick(16); g.push16(0x70AA); g.pc = 0x35EF; return;
            }
            0x70AA => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC34, g.a);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7104;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x70B5;
                if g.should_yield() { return; }
                continue;
            }
            0x70B5 => {
                g.tick(12); g.set_hl(0x7B91);
                g.tick(8); g.b = 0x1C;
                g.tick(16); g.push16(0x70BD); g.pc = 0x3E84; return;
            }
            0x70BD => {
                g.tick(16); g.push16(0x70C0); g.pc = 0x373E; return;
            }
            0x70C0 => {
                g.tick(8); g.a = 0xB6;
                g.tick(16); g.push16(0x70C5); g.pc = 0x3736; return;
            }
            0x70C5 => {
                g.tick(12); g.set_hl(0x7197);
                g.tick(16); g.push16(0x70CB); g.pc = 0x3C36; return;
            }
            0x70CB => {
                g.tick(12); g.set_hl(0xCC47);
                g.tick(8); g.a = 0x03;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.write8(0xFFA9, g.a);
                g.tick(12); g.write8(0xCC42, g.a);
                g.tick(16); g.push16(0x70DB); g.pc = 0x20DB; return;
            }
            0x70DB => {
                g.tick(12); g.set_hl(0xCC47);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x711D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x70E2;
                if g.should_yield() { return; }
                continue;
            }
            0x70E2 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x711D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x70E6;
                if g.should_yield() { return; }
                continue;
            }
            0x70E6 => {
                g.tick(8); g.b = 0x0A;
                g.pc = 0x70E8;
                if g.should_yield() { return; }
            }
            0x70E8 => {
                g.tick(16); g.push16(0x70EB); g.pc = 0x1E64; return;
            }
            0x70EB => {
                g.tick(16); g.push16(0x70EE); g.pc = 0x2149; return;
            }
            0x70EE => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x70E8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x70F1;
                if g.should_yield() { return; }
                continue;
            }
            0x70F1 => {
                g.tick(16); g.push16(0x70F4); g.pc = 0x71AC; return;
            }
            0x70F4 => {
                g.tick(12); g.set_hl(0x719D);
                g.tick(16); g.push16(0x70FA); g.pc = 0x3C36; return;
            }
            0x70FA => {
                g.tick(12);
                g.pc = 0x710D;
                if g.should_yield() { return; }
                continue;
            }
            0x70FC => {
                g.tick(12); g.set_hl(0x7188);
                g.tick(16); g.push16(0x7102); g.pc = 0x3C36; return;
            }
            0x7102 => {
                g.tick(12);
                g.pc = 0x710D;
                if g.should_yield() { return; }
                continue;
            }
            0x7104 => {
                g.tick(16); g.push16(0x7107); g.pc = 0x71AC; return;
            }
            0x7107 => {
                g.tick(12); g.set_hl(0x71A2);
                g.tick(16); g.push16(0x710D); g.pc = 0x3C36; return;
            }
            0x710D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xCC47);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC34, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x711D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD357);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_hl(0x580C);
                g.tick(8); g.b = 0x3D;
                g.tick(16); g.push16(0x712C); g.pc = 0x3E84; return;
            }
            0x712C => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD357, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7161 => {
                if !g.flag_c() {
                    g.tick(16); g.push16(0x7164); g.pc = 0x0A06; return;
                }
                g.tick(12);
                g.pc = 0x7164;
                if g.should_yield() { return; }
                continue;
            }
            0x7164 => {
                g.tick(16); g.push16(0x7167); g.pc = 0x1E64; return;
            }
            0x7167 => {
                g.tick(16); g.push16(0x716A); g.pc = 0x211F; return;
            }
            0x716A => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7164;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x716D;
                if g.should_yield() { return; }
                continue;
            }
            0x716D => {
                g.tick(8); g.b = 0x0A;
                g.pc = 0x716F;
                if g.should_yield() { return; }
            }
            0x716F => {
                g.tick(16); g.push16(0x7172); g.pc = 0x1E64; return;
            }
            0x7172 => {
                g.tick(16); g.push16(0x7175); g.pc = 0x2149; return;
            }
            0x7175 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x716F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7178;
                if g.should_yield() { return; }
                continue;
            }
            0x7178 => {
                g.tick(12); g.a = g.read8(0xCC3E);
                g.tick(12); g.write8(0xCC3D, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_71ac(g: &mut Gb) {
    loop {
        match g.pc {
            0x71AC => {
                g.tick(16); g.push16(0x71AF); g.pc = 0x3DDB; return;
            }
            0x71AF => {
                g.tick(8); g.a = 0xFF;
                g.tick(8); g.write8(0xFFAA, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFF01, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFAD, g.a);
                g.tick(8); g.a = 0x80;
                g.tick(8); g.write8(0xFF02, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x71BF => {
                g.tick(12); g.a = g.read8(0xD124);
                g.tick(8); g.alu_cp(0x14);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x742D;
                    return;
                }
                g.tick(12);
                g.pc = 0x71C7;
                if g.should_yield() { return; }
                continue;
            }
            0x71C7 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0x725C);
                g.tick(12); g.set_de(0x0003);
                g.tick(16); g.push16(0x71D1); g.pc = 0x7221; return;
            }
            0x71D1 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x71EA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x71D3;
                if g.should_yield() { return; }
                continue;
            }
            0x71D3 => {
                g.tick(12); g.set_hl(0x7266);
                g.tick(12); g.set_de(0x0005);
                g.tick(16); g.push16(0x71DC); g.pc = 0x7221; return;
            }
            0x71DC => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x71F2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x71DE;
                if g.should_yield() { return; }
                continue;
            }
            0x71DE => {
                g.tick(12); g.set_hl(0x7285);
                g.tick(12); g.set_de(0x0009);
                g.tick(16); g.push16(0x71E7); g.pc = 0x7221; return;
            }
            0x71E7 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x71FC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x71E9;
                if g.should_yield() { return; }
                continue;
            }
            0x71E9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x71EA => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.set_de(0x71E9);
                g.tick(8); g.push16(g.de());
                g.tick(4); g.pc = g.hl(); return;
            }
            0x71F2 => {
                g.tick(16); g.push16(0x71F5); g.pc = 0x722F; return;
            }
            0x71F5 => {
                g.tick(16); g.push16(0x71F8); g.pc = 0x724A; return;
            }
            0x71F8 => {
                g.tick(16); g.push16(0x71FB); g.pc = 0x16F0; return;
            }
            0x71FB => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x71FC => {
                g.tick(16); g.push16(0x71FF); g.pc = 0x722F; return;
            }
            0x71FF => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x7203); g.pc = 0x724A; return;
            }
            0x7203 => {
                g.tick(16); g.push16(0x7206); g.pc = 0x16F0; return;
            }
            0x7206 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x720A); g.pc = 0x723C; return;
            }
            0x720A => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                g.a = g.a | 0x40;
                g.tick(12); g.write8(0xD72F, g.a);
                g.tick(16); g.push16(0x7219); g.pc = 0x1723; return;
            }
            0x7219 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD72F, g.a);
                g.tick(16); g.push16(0x7220); g.pc = 0x231C; return;
            }
            0x7220 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7221 => {
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.pc = 0x7222;
                if g.should_yield() { return; }
            }
            0x7222 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x722E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7227;
                if g.should_yield() { return; }
                continue;
            }
            0x7227 => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x722D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x722A;
                if g.should_yield() { return; }
                continue;
            }
            0x722A => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12);
                g.pc = 0x7222;
                if g.should_yield() { return; }
                continue;
            }
            0x722D => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.pc = 0x722E;
                if g.should_yield() { return; }
            }
            0x722E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x722F => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x723C => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(16); g.push16(0x7248); g.pc = 0x724A; return;
            }
            0x7248 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x724A => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x0014);
                g.pc = 0x7251;
                if g.should_yield() { return; }
            }
            0x7251 => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7259;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7255;
                if g.should_yield() { return; }
                continue;
            }
            0x7255 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(12);
                g.pc = 0x7251;
                if g.should_yield() { return; }
                continue;
            }
            0x7259 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7263 => {
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.write8(g.hl(), v_t);
                g.tick(8); g.push16(0x7266); g.pc = 0x0038; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_7266(g: &mut Gb) {
    loop {
        match g.pc {
            0x7266 => {
                g.tick(12); g.set_bc(0x0C00);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.set_de(0x0003);
                g.tick(4);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.c = 0x07;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(8); g.b = 0x0D;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); g.do_stop(); g.pc = 0x727C; return;
            }
            0x727C => {
                g.tick(4);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.set_de(0x0611);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.c = 0x0D;
                g.tick(8); g.push16(0x7285); g.pc = 0x0038; return;
            }
            0x7285 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.c = 0x11;
                g.tick(12);
                g.pc = 0x72FF;
                if g.should_yield() { return; }
                continue;
            }
            0x72FF => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_or(v_t);
                g.pc = 0x7301;
                return;
            }
            0x738F => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x0F;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x739C); g.pc = 0x3010; return;
            }
            0x739C => {
                g.tick(12); g.set_hl(0xC3C1);
                g.tick(12); g.set_bc(0x0106);
                g.tick(16); g.push16(0x73A5); g.pc = 0x1692; return;
            }
            0x73A5 => {
                g.tick(12); g.set_hl(0xC3C0);
                g.tick(12); g.set_de(0xD346);
                g.tick(8); g.c = 0xA3;
                g.tick(16); g.push16(0x73B0); g.pc = 0x13AD; return;
            }
            0x73B0 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x73BE => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                g.a = g.a | 0x40;
                g.tick(12); g.write8(0xD72F, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD12C, g.a);
                g.tick(8); g.a = 0x0E;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x73D2); g.pc = 0x3010; return;
            }
            0x73D2 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCC29, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCC28, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC24, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC25, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.write8(0xCC2A, g.a);
                g.tick(12); g.write8(0xCC37, g.a);
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                g.a = g.a & 0xBF;
                g.tick(12); g.write8(0xD72F, g.a);
                g.tick(16); g.push16(0x73FB); g.pc = 0x3AAB; return;
            }
            0x73FB => {
                g.tick(16); g.push16(0x73FE); g.pc = 0x3BD9; return;
            }
            0x73FE => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x740D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7402;
                if g.should_yield() { return; }
                continue;
            }
            0x7402 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x740D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7406;
                if g.should_yield() { return; }
                continue;
            }
            0x7406 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD12D, g.a);
                g.tick(12);
                g.pc = 0x7420;
                if g.should_yield() { return; }
                continue;
            }
            0x740D => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD12D, g.a);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(12); g.write8(0xD12C, g.a);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC28);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7420;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x741F;
                if g.should_yield() { return; }
                continue;
            }
            0x741F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7420 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD12D, g.a);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(12); g.write8(0xD12C, g.a);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x742D => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                g.a = g.a | 0x40;
                g.tick(12); g.write8(0xD72F, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD12C, g.a);
                g.tick(12); g.write8(0xD12D, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCC29, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC28, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCC24, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xCC25, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC2A, g.a);
                g.tick(12); g.write8(0xCC37, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD12B);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7461;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7460;
                if g.should_yield() { return; }
                continue;
            }
            0x7460 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x7461;
                if g.should_yield() { return; }
            }
            0x7461 => {
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x746A); g.pc = 0x74E7; return;
            }
            0x746A => {
                g.tick(12); g.a = g.read8(0xD12B);
                g.tick(12); g.set_hl(0x751A);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.a = 0x05;
                g.pc = 0x7475;
                if g.should_yield() { return; }
            }
            0x7475 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7475;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7479;
                if g.should_yield() { return; }
                continue;
            }
            0x7479 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(g.de());
                g.tick(12); g.a = g.read8(0xD12B);
                g.tick(8); g.alu_cp(0x05);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x748D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7488;
                if g.should_yield() { return; }
                continue;
            }
            0x7488 => {
                g.tick(16); g.push16(0x748B); g.pc = 0x5B67; return;
            }
            0x748B => {
                g.tick(12);
                g.pc = 0x7490;
                if g.should_yield() { return; }
                continue;
            }
            0x748D => {
                g.tick(16); g.push16(0x7490); g.pc = 0x16F0; return;
            }
            0x7490 => {
                g.tick(16); g.push16(0x7493); g.pc = 0x231C; return;
            }
            0x7493 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_bc(0x0016);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x749E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x749B;
                if g.should_yield() { return; }
                continue;
            }
            0x749B => {
                g.tick(12); g.set_bc(0x002A);
                g.pc = 0x749E;
                if g.should_yield() { return; }
            }
            0x749E => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(16); g.push16(0x74A7); g.pc = 0x1723; return;
            }
            0x74A7 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD12B, g.a);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x74B3); g.pc = 0x3AAB; return;
            }
            0x74B3 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x74D0;
                    return;
                }
                g.tick(8);
                g.pc = 0x74B8;
                if g.should_yield() { return; }
                continue;
            }
            0x74B8 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(12); g.write8(0xD12C, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x74D0;
                    return;
                }
                g.tick(8);
                g.pc = 0x74C1;
                if g.should_yield() { return; }
                continue;
            }
            0x74C1 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD12D, g.a);
                g.tick(8); g.c = 0x0F;
                g.tick(16); g.push16(0x74CB); g.pc = 0x372F; return;
            }
            0x74CB => {
                g.tick(16); g.push16(0x74CE); g.pc = 0x74FF; return;
            }
            0x74CE => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_74d0(g: &mut Gb) {
    loop {
        match g.pc {
            0x74D0 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.write8(0xD12C, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD12D, g.a);
                g.tick(8); g.c = 0x0F;
                g.tick(16); g.push16(0x74E2); g.pc = 0x372F; return;
            }
            0x74E2 => {
                g.tick(16); g.push16(0x74E5); g.pc = 0x74FF; return;
            }
            0x74E5 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x74E7 => {
                g.tick(12); g.set_de(0xCEE9);
                g.tick(12); g.set_bc(0x0506);
                g.pc = 0x74ED;
                if g.should_yield() { return; }
            }
            0x74ED => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x74ED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x74F3;
                if g.should_yield() { return; }
                continue;
            }
            0x74F3 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_bc(0x000E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.c = 0x06;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x74ED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x74FE;
                if g.should_yield() { return; }
                continue;
            }
            0x74FE => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x74FF => {
                g.tick(12); g.set_de(0xCEE9);
                g.tick(12); g.set_bc(0x0506);
                g.pc = 0x7505;
                if g.should_yield() { return; }
            }
            0x7505 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7505;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x750B;
                if g.should_yield() { return; }
                continue;
            }
            0x750B => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_bc(0x000E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.c = 0x06;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7505;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7516;
                if g.should_yield() { return; }
                continue;
            }
            0x7516 => {
                g.tick(16); g.push16(0x7519); g.pc = 0x231C; return;
            }
            0x7519 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x751A => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.l; g.write8(g.hl(), v_t);
                g.tick(8); g.b = 0x03;
                g.tick(4);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.l; g.write8(g.hl(), v_t);
                g.tick(8); g.b = 0x03;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.l; g.write8(g.hl(), v_t);
                g.tick(8); g.b = 0x03;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.l; g.write8(g.hl(), v_t);
                g.tick(8); g.b = 0x03;
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.l; g.write8(g.hl(), v_t);
                g.tick(4); g.op_rlca();
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4);
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.l; g.write8(g.hl(), v_t);
                g.tick(4); g.op_rlca();
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12); g.set_bc(0x757E);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4); let v_t = g.l; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x758A;
                if g.should_yield() { return; }
            }
            0x758A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x0C);
                g.tick(16); g.push16(0x7598); g.pc = 0x767E; return;
            }
            0x7598 => {
                g.tick(12); g.a = g.read8(0xCD41);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x75B7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x759E;
                if g.should_yield() { return; }
                continue;
            }
            0x759E => {
                g.tick(12); g.set_hl(0xC487);
                g.tick(12); g.set_bc(0x0507);
                g.tick(16); g.push16(0x75A7); g.pc = 0x16F0; return;
            }
            0x75A7 => {
                g.tick(16); g.push16(0x75AA); g.pc = 0x231C; return;
            }
            0x75AA => {
                g.tick(8); g.a = 0x0C;
                g.tick(8); g.write8(0xFFFB, g.a);
                g.tick(12); g.set_hl(0xC49D);
                g.tick(12); g.set_de(0x766A);
                g.tick(16);
                g.pc = 0x1723;
                return;
            }
            0x75B7 => {
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_hl(0xC47C);
                g.tick(12); g.a = g.read8(0xCD42);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.b = 0x05;
                g.tick(8); g.a = 0x12;
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.set_de(0xFFD8);
                g.pc = 0x75CD;
                if g.should_yield() { return; }
            }
            0x75CD => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x75CD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x75D3;
                if g.should_yield() { return; }
                continue;
            }
            0x75D3 => {
                g.tick(12); g.set_de(0xFFEC);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(16); g.push16(0x75DB); g.pc = 0x16F0; return;
            }
            0x75DB => {
                g.tick(16); g.push16(0x75DE); g.pc = 0x231C; return;
            }
            0x75DE => {
                g.tick(12); g.set_hl(0xC490);
                g.tick(12); g.a = g.read8(0xCD42);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12); g.set_de(0xFFD8);
                g.tick(12); g.a = g.read8(0xCD41);
                g.pc = 0x75EF;
                if g.should_yield() { return; }
            }
            0x75EF => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x75EF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x75F3;
                if g.should_yield() { return; }
                continue;
            }
            0x75F3 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD41, g.a);
                g.tick(12); g.set_de(0xCD3D);
                g.pc = 0x75FA;
                if g.should_yield() { return; }
            }
            0x75FA => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x7635);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x761E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7602;
                if g.should_yield() { return; }
                continue;
            }
            0x7602 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x7604;
                if g.should_yield() { return; }
            }
            0x7604 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x760E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7607;
                if g.should_yield() { return; }
                continue;
            }
            0x7607 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x50);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7607;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x760C;
                if g.should_yield() { return; }
                continue;
            }
            0x760C => {
                g.tick(12);
                g.pc = 0x7604;
                if g.should_yield() { return; }
                continue;
            }
            0x760E => {
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x7611;
                if g.should_yield() { return; }
            }
            0x7611 => {
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(16); g.push16(0x7617); g.pc = 0x1723; return;
            }
            0x7617 => {
                g.tick(12); g.set_bc(0x0028);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12);
                g.pc = 0x75FA;
                if g.should_yield() { return; }
                continue;
            }
            0x761E => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xCD42);
                g.tick(8); g.write8(0xFFFB, g.a);
                g.tick(12); g.set_hl(0xC490);
                g.tick(12); g.a = g.read8(0xCD42);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12); g.set_de(0x766A);
                g.tick(16);
                g.pc = 0x1723;
                return;
            }
            0x767E => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD172);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x768A); g.pc = 0x3A74; return;
            }
            0x768A => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(8); g.c = 0x05;
                g.tick(12); g.set_hl(0xCD3D);
                g.pc = 0x7691;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_7691(g: &mut Gb) {
    loop {
        match g.pc {
            0x7691 => {
                g.tick(8); g.push16(g.hl());
                g.pc = 0x7692;
                if g.should_yield() { return; }
            }
            0x7692 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x76C9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7695;
                if g.should_yield() { return; }
                continue;
            }
            0x7695 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x76C9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7699;
                if g.should_yield() { return; }
                continue;
            }
            0x7699 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.set_hl(0x76CB);
                g.pc = 0x769E;
                if g.should_yield() { return; }
            }
            0x769E => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7692;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x76A3;
                if g.should_yield() { return; }
                continue;
            }
            0x76A3 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x76AA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x76A6;
                if g.should_yield() { return; }
                continue;
            }
            0x76A6 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x769E;
                if g.should_yield() { return; }
                continue;
            }
            0x76AA => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCD43, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCD41);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD41, g.a);
                g.tick(12); g.a = g.read8(0xCD42);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x76C3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x76BF;
                if g.should_yield() { return; }
                continue;
            }
            0x76BF => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCD42, g.a);
                g.pc = 0x76C3;
                if g.should_yield() { return; }
            }
            0x76C3 => {
                g.tick(12); g.a = g.read8(0xCD43);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12);
                g.pc = 0x7691;
                if g.should_yield() { return; }
                continue;
            }
            0x76C9 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x76E7 => {
                g.tick(12); g.set_hl(0xD0D6);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_rr(g.a); g.a = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x76F7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x76F5;
                if g.should_yield() { return; }
                continue;
            }
            0x76F5 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.pc = 0x76F7;
                if g.should_yield() { return; }
            }
            0x76F7 => {
                g.tick(12); g.set_hl(0xD014);
                g.tick(12); g.set_de(0xD022);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x7709;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x7703;
                if g.should_yield() { return; }
                continue;
            }
            0x7703 => {
                g.tick(12); g.set_hl(0xCFE5);
                g.tick(12); g.set_de(0xCFF3);
                g.pc = 0x7709;
                if g.should_yield() { return; }
            }
            0x7709 => {
                g.tick(12); g.set_bc(0xCEEC);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(12); g.a = g.read8(0xD0D7);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(12); g.write8(0xCEED, g.a);
                g.tick(12); g.a = g.read8(0xD0D6);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCEEE, g.a);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7738;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x772C;
                if g.should_yield() { return; }
                continue;
            }
            0x772C => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7744;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7738;
                if g.should_yield() { return; }
                continue;
            }
            0x7738 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(12); g.write8(0xCEED, g.a);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCEEE, g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.pc = 0x7744;
                if g.should_yield() { return; }
            }
            0x7744 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0xC45E);
                g.tick(8); g.a = 0x01;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7752;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x774E;
                if g.should_yield() { return; }
                continue;
            }
            0x774E => {
                g.tick(12); g.set_hl(0xC3CA);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x7752;
                if g.should_yield() { return; }
            }
            0x7752 => {
                g.tick(12); g.write8(0xCF93, g.a);
                g.tick(8); g.a = 0x48;
                g.tick(16); g.push16(0x775A); g.pc = 0x3EB4; return;
            }
            0x775A => {
                g.tick(8); g.a = 0x00;
                g.tick(16); g.push16(0x775F); g.pc = 0x3EB4; return;
            }
            0x775F => {
                g.tick(8); g.a = 0x49;
                g.tick(16); g.push16(0x7764); g.pc = 0x3EB4; return;
            }
            0x7764 => {
                g.tick(12); g.set_hl(0x4E08);
                g.tick(8); g.b = 0x0F;
                g.tick(16); g.push16(0x776C); g.pc = 0x3E84; return;
            }
            0x776C => {
                g.tick(12); g.set_hl(0x7784);
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.a = g.read8(0xCFD2);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x777A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7777;
                if g.should_yield() { return; }
                continue;
            }
            0x7777 => {
                g.tick(12); g.a = g.read8(0xCFCC);
                g.pc = 0x777A;
                if g.should_yield() { return; }
            }
            0x777A => {
                g.tick(8); g.alu_cp(0x08);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7781;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x777E;
                if g.should_yield() { return; }
                continue;
            }
            0x777E => {
                g.tick(12); g.set_hl(0x7789);
                g.pc = 0x7781;
                if g.should_yield() { return; }
            }
            0x7781 => {
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x79CC => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A1E;
                    return;
                }
                g.tick(8);
                g.pc = 0x79CE;
                if g.should_yield() { return; }
                continue;
            }
            0x79CE => {
                g.tick(4); g.op_rla();
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.e; g.b = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A23;
                    return;
                }
                g.tick(8);
                g.pc = 0x79D3;
                if g.should_yield() { return; }
                continue;
            }
            0x79D3 => {
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_t = g.e; g.b = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A28;
                    return;
                }
                g.tick(8);
                g.pc = 0x79D8;
                if g.should_yield() { return; }
                continue;
            }
            0x79D8 => {
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.e; g.h = v_t;
                g.tick(4); let v_t = g.e; g.b = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A2D;
                    return;
                }
                g.tick(8);
                g.pc = 0x79DD;
                if g.should_yield() { return; }
                continue;
            }
            0x79DD => {
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(4); let v_t = g.e; g.b = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A32;
                    return;
                }
                g.tick(8);
                g.pc = 0x79E2;
                if g.should_yield() { return; }
                continue;
            }
            0x79E2 => {
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.b = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A37;
                    return;
                }
                g.tick(8);
                g.pc = 0x79E7;
                if g.should_yield() { return; }
                continue;
            }
            0x79E7 => {
                g.tick(4); g.op_rla();
                g.tick(4); let v_t = g.h; g.alu_and(v_t);
                g.tick(4); let v_t = g.e; g.b = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A3C;
                    return;
                }
                g.tick(8);
                g.pc = 0x79EC;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_79ec(g: &mut Gb) {
    loop {
        match g.pc {
            0x79EC => {
                g.tick(4); g.op_rla();
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x2843;
                    return;
                }
                g.tick(12);
                g.pc = 0x79F0;
                if g.should_yield() { return; }
                continue;
            }
            0x79F0 => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); g.op_rla();
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.e; g.b = v_t;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A46;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x79F6;
                if g.should_yield() { return; }
                continue;
            }
            0x79F6 => {
                g.tick(4); g.op_rla();
                g.pc = 0x79F7;
                return;
            }
            0x7A0F => {
                g.tick(12); g.set_hl(0xD162);
                g.tick(12); g.a = g.read8(0xCF94);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A1B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A18;
                if g.should_yield() { return; }
                continue;
            }
            0x7A18 => {
                g.tick(12); g.set_hl(0xDA7F);
                g.pc = 0x7A1B;
                if g.should_yield() { return; }
            }
            0x7A1B => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.pc = 0x7A1E;
                if g.should_yield() { return; }
            }
            0x7A1E => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.pc = 0x7A28;
                if g.should_yield() { return; }
            }
            0x7A23 => {
                g.tick(4);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.pc = 0x7A28;
                if g.should_yield() { return; }
            }
            0x7A28 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A28;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A2E;
                if g.should_yield() { return; }
                continue;
            }
            0x7A2D => {
                g.tick(12); g.a = g.read8(0x7221);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x0516;
                    return;
                }
                g.tick(12);
                g.pc = 0x7A33;
                if g.should_yield() { return; }
                continue;
            }
            0x7A2E => {
                g.tick(12); g.set_hl(0xD272);
                g.tick(8); g.d = 0x05;
                g.pc = 0x7A33;
                if g.should_yield() { return; }
            }
            0x7A32 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.pc = 0x7A33;
                if g.should_yield() { return; }
            }
            0x7A33 => {
                g.tick(12); g.a = g.read8(0xCF94);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.pc = 0x7A37;
                if g.should_yield() { return; }
            }
            0x7A37 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A3E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A39;
                if g.should_yield() { return; }
                continue;
            }
            0x7A39 => {
                g.tick(12); g.set_hl(0xDD29);
                g.pc = 0x7A3C;
                if g.should_yield() { return; }
            }
            0x7A3C => {
                g.tick(8); g.d = 0x13;
                g.pc = 0x7A3E;
                if g.should_yield() { return; }
            }
            0x7A3E => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x7A44); g.pc = 0x3A6A; return;
            }
            0x7A44 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.pc = 0x7A47;
                if g.should_yield() { return; }
            }
            0x7A46 => {
                g.tick(8); g.push16(0x7A47); g.pc = 0x0008; return;
            }
            0x7A47 => {
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A4D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A4A;
                if g.should_yield() { return; }
                continue;
            }
            0x7A4A => {
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7A4D => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_bc(0x000B);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_bc(0xD2B4);
                g.tick(12); g.a = g.read8(0xCF94);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A5F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A5C;
                if g.should_yield() { return; }
                continue;
            }
            0x7A5C => {
                g.tick(12); g.set_bc(0xDE05);
                g.pc = 0x7A5F;
                if g.should_yield() { return; }
            }
            0x7A5F => {
                g.tick(16); g.push16(0x7A62); g.pc = 0x3908; return;
            }
            0x7A62 => {
                g.tick(12); g.set_hl(0xD16A);
                g.tick(12); g.set_bc(0x002C);
                g.tick(12); g.a = g.read8(0xCF94);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A74;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A6E;
                if g.should_yield() { return; }
                continue;
            }
            0x7A6E => {
                g.tick(12); g.set_hl(0xDA95);
                g.tick(12); g.set_bc(0x0021);
                g.pc = 0x7A74;
                if g.should_yield() { return; }
            }
            0x7A74 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x7A7A); g.pc = 0x3A74; return;
            }
            0x7A7A => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.a = g.read8(0xCF94);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7A8B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A82;
                if g.should_yield() { return; }
                continue;
            }
            0x7A82 => {
                g.tick(12); g.set_bc(0x0021);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_bc(0xDD29);
                g.tick(12);
                g.pc = 0x7A92;
                if g.should_yield() { return; }
                continue;
            }
            0x7A8B => {
                g.tick(12); g.set_bc(0x002C);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_bc(0xD272);
                g.pc = 0x7A92;
                if g.should_yield() { return; }
            }
            0x7A92 => {
                g.tick(16); g.push16(0x7A95); g.pc = 0x3908; return;
            }
            0x7A95 => {
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(12); g.a = g.read8(0xCF94);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7AA1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7A9E;
                if g.should_yield() { return; }
                continue;
            }
            0x7A9E => {
                g.tick(12); g.set_hl(0xDE05);
                g.pc = 0x7AA1;
                if g.should_yield() { return; }
            }
            0x7AA1 => {
                g.tick(12); g.set_bc(0x000B);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x7AAA); g.pc = 0x3A74; return;
            }
            0x7AAA => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_bc(0x000B);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.set_bc(0xD2F6);
                g.tick(12); g.a = g.read8(0xCF94);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7ABC;
                    return;
                }
                g.tick(8);
                g.pc = 0x7AB9;
                if g.should_yield() { return; }
                continue;
            }
            0x7AB9 => {
                g.tick(12); g.set_bc(0xDEE1);
                g.pc = 0x7ABC;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_7abc(g: &mut Gb) {
    loop {
        match g.pc {
            0x7ABC => {
                g.tick(16);
                g.pc = 0x3908;
                return;
            }
            0x7ABF => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x3D;
                g.tick(16); g.push16(0x7AC9); g.pc = 0x3EB4; return;
            }
            0x7AC9 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x7AD1); g.pc = 0x2F66; return;
            }
            0x7AD1 => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x7AD6); g.pc = 0x372F; return;
            }
            0x7AD6 => {
                g.tick(8); g.a = 0x3A;
                g.tick(16); g.push16(0x7ADB); g.pc = 0x3EB4; return;
            }
            0x7ADB => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(12); g.set_hl(0xD309);
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x7AEA); g.pc = 0x3EB4; return;
            }
            0x7AEA => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7F7F => {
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
                g.tick(4);
                g.pc = 0x7F8A;
                if g.should_yield() { return; }
            }
            0x7F8A => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x7F93;
                if g.should_yield() { return; }
            }
            0x7F93 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x7F96;
                if g.should_yield() { return; }
            }
            0x7F96 => {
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
                g.tick(4);
                g.pc = 0x7FC9;
                if g.should_yield() { return; }
            }
            0x7FC9 => {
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
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x8000;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

