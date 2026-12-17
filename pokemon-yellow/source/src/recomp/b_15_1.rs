// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x15 (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_15_633b(g: &mut Gb) {
    loop {
        match g.pc {
            0x633B => {
                g.tick(16); g.push16(0x633E); g.pc = 0x3C36; return;
            }
            0x633E => {
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(8); g.alu_cp(0x06);
                g.tick(12); g.set_hl(0x6472);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6435;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6349;
                if g.should_yield() { return; }
                continue;
            }
            0x6349 => {
                g.tick(12); g.set_de(0xCD3F);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.set_hl(0xCD41);
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.c = 0x02;
                g.pc = 0x635F;
                if g.should_yield() { return; }
            }
            0x635F => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.a = 0x0B;
                g.tick(16); g.push16(0x6367); g.pc = 0x3EB4; return;
            }
            0x6367 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x635F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x636D;
                if g.should_yield() { return; }
                continue;
            }
            0x636D => {
                g.tick(12); g.set_hl(0x645A);
                g.tick(16); g.push16(0x6373); g.pc = 0x3C36; return;
            }
            0x6373 => {
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x637B); g.pc = 0x3010; return;
            }
            0x637B => {
                g.tick(16); g.push16(0x637E); g.pc = 0x35EF; return;
            }
            0x637E => {
                g.tick(12); g.set_hl(0x6469);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6435;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6388;
                if g.should_yield() { return; }
                continue;
            }
            0x6388 => {
                g.tick(12); g.set_hl(0xCD3F);
                g.tick(8); g.write8(0xFF9F, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFFA0, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFFA1, g.a);
                g.tick(16); g.push16(0x6396); g.pc = 0x35C3; return;
            }
            0x6396 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x639E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6398;
                if g.should_yield() { return; }
                continue;
            }
            0x6398 => {
                g.tick(12); g.set_hl(0x6486);
                g.tick(16);
                g.pc = 0x6435;
                if g.should_yield() { return; }
                continue;
            }
            0x639E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xDA47, g.a);
                g.tick(12); g.set_hl(0xCD3E);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.set_de(0xD348);
                g.tick(8); g.c = 0x03;
                g.tick(8); g.a = 0x0C;
                g.tick(16); g.push16(0x63B1); g.pc = 0x3EB4; return;
            }
            0x63B1 => {
                g.tick(8); g.a = 0xB2;
                g.tick(16); g.push16(0x63B6); g.pc = 0x3736; return;
            }
            0x63B6 => {
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x63BE); g.pc = 0x3010; return;
            }
            0x63BE => {
                g.tick(12); g.set_hl(0x6481);
                g.tick(16); g.push16(0x63C4); g.pc = 0x3C36; return;
            }
            0x63C4 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCF94, g.a);
                g.tick(16); g.push16(0x63CC); g.pc = 0x3A59; return;
            }
            0x63CC => {
                g.tick(12); g.a = g.read8(0xDA5E);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_bc(0x002C);
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xD172);
                g.tick(16); g.push16(0x63E1); g.pc = 0x3A74; return;
            }
            0x63E1 => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCEE9, g.a);
                g.tick(8); g.a = 0x3E;
                g.tick(16); g.push16(0x63ED); g.pc = 0x3EB4; return;
            }
            0x63ED => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.set_hl(0xD16B);
                g.tick(16); g.push16(0x63F5); g.pc = 0x3A74; return;
            }
            0x63F5 => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_bc(0x0021);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.a = g.read8(0xD162);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.set_hl(0x4E18);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x640F); g.pc = 0x3E84; return;
            }
            0x640F => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6419;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6411;
                if g.should_yield() { return; }
                continue;
            }
            0x6411 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(16); g.push16(0x6417); g.pc = 0x118B; return;
            }
            0x6417 => {
                g.tick(12);
                g.pc = 0x6430;
                if g.should_yield() { return; }
                continue;
            }
            0x6419 => {
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xD430, g.a);
                g.tick(12); g.set_hl(0x44FA);
                g.tick(8); g.b = 0x3F;
                g.tick(12); g.set_hl(0x3E84);
                g.tick(8); g.e = 0x22;
                g.tick(12); g.set_hl(0x4000);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x6430); g.pc = 0x3E84; return;
            }
            0x6430 => {
                g.tick(12); g.set_hl(0x645F);
                g.tick(12);
                g.pc = 0x643B;
                if g.should_yield() { return; }
                continue;
            }
            0x6435 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(12); g.write8(0xDA61, g.a);
                g.pc = 0x643B;
                if g.should_yield() { return; }
            }
            0x643B => {
                g.tick(16); g.push16(0x643E); g.pc = 0x3C36; return;
            }
            0x643E => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x64B1 => {
                g.tick(16);
                g.pc = 0x3C29;
                return;
            }
            0x64B7 => {
                g.tick(12); g.a = g.read8(0xD727);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x64E9;
                    return;
                }
                g.tick(8);
                g.pc = 0x64BE;
                if g.should_yield() { return; }
                continue;
            }
            0x64BE => {
                g.tick(12); g.set_hl(0x64F2);
                g.tick(16); g.push16(0x64C4); g.pc = 0x3C36; return;
            }
            0x64C4 => {
                g.tick(16); g.push16(0x64C7); g.pc = 0x35EF; return;
            }
            0x64C7 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x64E4;
                    return;
                }
                g.tick(8);
                g.pc = 0x64CD;
                if g.should_yield() { return; }
                continue;
            }
            0x64CD => {
                g.tick(12); g.set_bc(0x4E01);
                g.tick(16); g.push16(0x64D3); g.pc = 0x3E3F; return;
            }
            0x64D3 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x64DF;
                    return;
                }
                g.tick(8);
                g.pc = 0x64D5;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_15_64d5(g: &mut Gb) {
    loop {
        match g.pc {
            0x64D5 => {
                g.tick(12); g.set_hl(0xD727);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x64F7);
                g.tick(12);
                g.pc = 0x64EC;
                if g.should_yield() { return; }
                continue;
            }
            0x64DF => {
                g.tick(12); g.set_hl(0x650B);
                g.tick(12);
                g.pc = 0x64EC;
                if g.should_yield() { return; }
                continue;
            }
            0x64E4 => {
                g.tick(12); g.set_hl(0x6501);
                g.tick(12);
                g.pc = 0x64EC;
                if g.should_yield() { return; }
                continue;
            }
            0x64E9 => {
                g.tick(12); g.set_hl(0x6506);
                g.pc = 0x64EC;
                if g.should_yield() { return; }
            }
            0x64EC => {
                g.tick(16); g.push16(0x64EF); g.pc = 0x3C36; return;
            }
            0x64EF => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6536 => {
                g.tick(16); g.push16(0x6539); g.pc = 0x654C; return;
            }
            0x6539 => {
                g.tick(16); g.push16(0x653C); g.pc = 0x3C29; return;
            }
            0x653C => {
                g.tick(12); g.set_hl(0x65B7);
                g.tick(12); g.set_de(0x65A9);
                g.tick(12); g.a = g.read8(0xD648);
                g.tick(16); g.push16(0x6548); g.pc = 0x30FC; return;
            }
            0x6548 => {
                g.tick(12); g.write8(0xD648, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x654C => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6554;
                if g.should_yield() { return; }
                continue;
            }
            0x6554 => {
                g.tick(12); g.set_hl(0x6570);
                g.tick(16); g.push16(0x655A); g.pc = 0x6573; return;
            }
            0x655A => {
                g.tick(16); g.push16(0x655D); g.pc = 0x659F; return;
            }
            0x655D => {
                g.tick(12); g.a = g.read8(0xD831);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6563;
                if g.should_yield() { return; }
                continue;
            }
            0x6563 => {
                g.tick(8); g.a = 0x5F;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0403);
                g.tick(8); g.a = 0x17;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            0x6573 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD73E);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFE0, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x657F;
                if g.should_yield() { return; }
            }
            0x657F => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x659B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6584;
                if g.should_yield() { return; }
                continue;
            }
            0x6584 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xFFE0);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6590;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x658D;
                if g.should_yield() { return; }
                continue;
            }
            0x658D => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x657F;
                if g.should_yield() { return; }
                continue;
            }
            0x6590 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x657F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6594;
                if g.should_yield() { return; }
                continue;
            }
            0x6594 => {
                g.tick(12); g.set_hl(0xD73E);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x659B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFE0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x659F => {
                g.tick(8); g.a = g.read8(0xFFE0);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x65A3;
                if g.should_yield() { return; }
                continue;
            }
            0x65A3 => {
                g.tick(12); g.set_hl(0xD831);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x65DD => {
                g.tick(12); g.a = g.read8(0xD837);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                g.tick(12); g.set_hl(0x65F5);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x65EA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x65E7;
                if g.should_yield() { return; }
                continue;
            }
            0x65E7 => {
                g.tick(12); g.set_hl(0x65F0);
                g.pc = 0x65EA;
                if g.should_yield() { return; }
            }
            0x65EA => {
                g.tick(16); g.push16(0x65ED); g.pc = 0x3C36; return;
            }
            0x65ED => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x65FB => {
                g.tick(12); g.set_hl(0x65B7);
                g.tick(16); g.push16(0x6601); g.pc = 0x3168; return;
            }
            0x6601 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6605 => {
                g.tick(12); g.set_hl(0x65C3);
                g.tick(16); g.push16(0x660B); g.pc = 0x3168; return;
            }
            0x660B => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x660F => {
                g.tick(12); g.set_hl(0x65CF);
                g.tick(16); g.push16(0x6615); g.pc = 0x3168; return;
            }
            0x6615 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x6714 => {
                g.tick(16); g.push16(0x6717); g.pc = 0x36EC; return;
            }
            0x6717 => {
                g.tick(16); g.push16(0x671A); g.pc = 0x3DD8; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_15_671a(g: &mut Gb) {
    loop {
        match g.pc {
            0x671A => {
                g.tick(16); g.push16(0x671D); g.pc = 0x16DD; return;
            }
            0x671D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5A08);
                g.tick(8); g.b = 0x3A;
                g.tick(16); g.push16(0x672E); g.pc = 0x3E84; return;
            }
            0x672E => {
                g.tick(16); g.push16(0x6731); g.pc = 0x3852; return;
            }
            0x6731 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x6739); g.pc = 0x3DD8; return;
            }
            0x6739 => {
                g.tick(16); g.push16(0x673C); g.pc = 0x2F83; return;
            }
            0x673C => {
                g.tick(16); g.push16(0x673F); g.pc = 0x3DC2; return;
            }
            0x673F => {
                g.tick(16); g.push16(0x6742); g.pc = 0x3DDB; return;
            }
            0x6742 => {
                g.tick(16);
                g.pc = 0x3DE0;
                return;
            }
            0x6745 => {
                g.tick(12); g.set_hl(0xC100);
                g.tick(12); g.set_de(0x0004);
                g.tick(12); g.a = g.read8(0xCF13);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x6753); g.pc = 0x684F; return;
            }
            0x6753 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFFEB, g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFFEC, g.a);
                g.tick(12); g.set_de(0x00FE);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFFED, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFFEE, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6765 => {
                g.tick(12); g.set_hl(0xC100);
                g.tick(12); g.set_de(0x0004);
                g.tick(12); g.a = g.read8(0xCF13);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x6773); g.pc = 0x684F; return;
            }
            0x6773 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD12F, g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD130, g.a);
                g.tick(12); g.set_de(0x00FE);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD131, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD132, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6789 => {
                g.tick(12); g.set_hl(0xC100);
                g.tick(12); g.set_de(0x0004);
                g.tick(12); g.a = g.read8(0xCF13);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x6797); g.pc = 0x684F; return;
            }
            0x6797 => {
                g.tick(8); g.a = g.read8(0xFFEB);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFFEC);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_de(0x00FE);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.a = g.read8(0xFFED);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFFEE);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x67A9 => {
                g.tick(12); g.set_hl(0xC100);
                g.tick(12); g.set_de(0x0004);
                g.tick(12); g.a = g.read8(0xCF13);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x67B7); g.pc = 0x684F; return;
            }
            0x67B7 => {
                g.tick(12); g.a = g.read8(0xD12F);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD130);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_de(0x00FE);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12); g.a = g.read8(0xD131);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD132);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x684F => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x685B => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_add(0x02);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0xC100);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_sub(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6871;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x686E;
                if g.should_yield() { return; }
                continue;
            }
            0x686E => {
                g.tick(16);
                g.pc = 0x68D4;
                return;
            }
            0x6871 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_add(0x09);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0xC100);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCD3F, g.a);
                g.tick(16); g.push16(0x6884); g.pc = 0x68DA; return;
            }
            0x6884 => {
                g.tick(12); g.a = g.read8(0xCD40);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0x3C;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x689A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x688D;
                if g.should_yield() { return; }
                continue;
            }
            0x688D => {
                g.tick(12); g.a = g.read8(0xCD41);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0x40;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x68AD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6896;
                if g.should_yield() { return; }
                continue;
            }
            0x6896 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16);
                g.pc = 0x68D4;
                return;
            }
            0x689A => {
                g.tick(12); g.a = g.read8(0xCD41);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0x40;
                g.tick(16); g.push16(0x68A3); g.pc = 0x3636; return;
            }
            0x68A3 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x68D4;
                    return;
                }
                g.tick(8);
                g.pc = 0x68A5;
                if g.should_yield() { return; }
                continue;
            }
            0x68A5 => {
                g.tick(16); g.push16(0x68A8); g.pc = 0x68FB; return;
            }
            0x68A8 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x68C1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x68AA;
                if g.should_yield() { return; }
                continue;
            }
            0x68AA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12);
                g.pc = 0x68D4;
                return;
            }
            0x68AD => {
                g.tick(12); g.a = g.read8(0xCD40);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0x3C;
                g.tick(16); g.push16(0x68B6); g.pc = 0x3636; return;
            }
            0x68B6 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x68D4;
                    return;
                }
                g.tick(8);
                g.pc = 0x68B8;
                if g.should_yield() { return; }
                continue;
            }
            0x68B8 => {
                g.tick(16); g.push16(0x68BB); g.pc = 0x68FB; return;
            }
            0x68BB => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x68C1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x68BD;
                if g.should_yield() { return; }
                continue;
            }
            0x68BD => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16);
                g.pc = 0x68D4;
                return;
            }
            0x68C1 => {
                g.tick(16); g.push16(0x68C4); g.pc = 0x692F; return;
            }
            0x68C4 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x68D4;
                    return;
                }
                g.tick(8);
                g.pc = 0x68CA;
                if g.should_yield() { return; }
                continue;
            }
            0x68CA => {
                g.tick(12); g.set_hl(0xCD60);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x68D2); g.pc = 0x3306; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_15_68d2(g: &mut Gb) {
    loop {
        match g.pc {
            0x68D2 => {
                g.tick(8); g.a = 0xFF;
                g.pc = 0x68D4;
                if g.should_yield() { return; }
            }
            0x68D4 => {
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x68DA => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_add(0x04);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0xC100);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCD40, g.a);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_add(0x06);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0xC100);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCD41, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x68FB => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6904;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6902;
                if g.should_yield() { return; }
                continue;
            }
            0x6902 => {
                g.tick(12);
                g.pc = 0x692D;
                if g.should_yield() { return; }
                continue;
            }
            0x6904 => {
                g.tick(12); g.a = g.read8(0xCD3F);
                g.tick(8); g.alu_cp(0x00);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6919;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x690B;
                if g.should_yield() { return; }
                continue;
            }
            0x690B => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6919;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x690F;
                if g.should_yield() { return; }
                continue;
            }
            0x690F => {
                g.tick(8); g.alu_cp(0x08);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6923;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6913;
                if g.should_yield() { return; }
                continue;
            }
            0x6913 => {
                g.tick(8); g.alu_cp(0x0C);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6923;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6917;
                if g.should_yield() { return; }
                continue;
            }
            0x6917 => {
                g.tick(12);
                g.pc = 0x692D;
                if g.should_yield() { return; }
                continue;
            }
            0x6919 => {
                g.tick(12); g.a = g.read8(0xCD41);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_cp(0x40);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x692B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6921;
                if g.should_yield() { return; }
                continue;
            }
            0x6921 => {
                g.tick(12);
                g.pc = 0x692D;
                if g.should_yield() { return; }
                continue;
            }
            0x6923 => {
                g.tick(12); g.a = g.read8(0xCD40);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_cp(0x3C);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x692D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x692B;
                if g.should_yield() { return; }
                continue;
            }
            0x692B => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x692D => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x692F => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x53);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x698E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x6937;
                if g.should_yield() { return; }
                continue;
            }
            0x6937 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_add(0x04);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0xC100);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFC);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x694A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6948;
                if g.should_yield() { return; }
                continue;
            }
            0x6948 => {
                g.tick(8); g.a = 0x0C;
                g.pc = 0x694A;
                if g.should_yield() { return; }
            }
            0x694A => {
                g.tick(12); g.write8(0xCD40, g.a);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(8); g.alu_add(0x06);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0xC100);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCD41, g.a);
                g.tick(12); g.a = g.read8(0xCD3F);
                g.tick(8); g.alu_cp(0x00);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x696D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6964;
                if g.should_yield() { return; }
                continue;
            }
            0x6964 => {
                g.tick(12); g.a = g.read8(0xCD40);
                g.tick(8); g.alu_cp(0x3C);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x698E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x696B;
                if g.should_yield() { return; }
                continue;
            }
            0x696B => {
                g.tick(12);
                g.pc = 0x6992;
                if g.should_yield() { return; }
                continue;
            }
            0x696D => {
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x697A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6971;
                if g.should_yield() { return; }
                continue;
            }
            0x6971 => {
                g.tick(12); g.a = g.read8(0xCD40);
                g.tick(8); g.alu_cp(0x3C);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x698E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6978;
                if g.should_yield() { return; }
                continue;
            }
            0x6978 => {
                g.tick(12);
                g.pc = 0x6992;
                if g.should_yield() { return; }
                continue;
            }
            0x697A => {
                g.tick(8); g.alu_cp(0x08);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6987;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x697E;
                if g.should_yield() { return; }
                continue;
            }
            0x697E => {
                g.tick(12); g.a = g.read8(0xCD41);
                g.tick(8); g.alu_cp(0x40);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x698E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6985;
                if g.should_yield() { return; }
                continue;
            }
            0x6985 => {
                g.tick(12);
                g.pc = 0x6992;
                if g.should_yield() { return; }
                continue;
            }
            0x6987 => {
                g.tick(12); g.a = g.read8(0xCD41);
                g.tick(8); g.alu_cp(0x40);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6992;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x698E;
                if g.should_yield() { return; }
                continue;
            }
            0x698E => {
                g.tick(8); g.a = 0xFF;
                g.tick(12);
                g.pc = 0x6993;
                if g.should_yield() { return; }
                continue;
            }
            0x6992 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x6993;
                if g.should_yield() { return; }
            }
            0x6993 => {
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

